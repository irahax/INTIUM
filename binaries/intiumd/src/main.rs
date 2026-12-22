//! Unprivileged user-level service manager daemon.

mod supervisor;

use intium_core::protocol::{parse_request, Request};
use signal_hook::consts::{SIGINT, SIGTERM};
use std::error::Error;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use supervisor::Supervisor;

const MAX_REQUEST_SIZE: usize = 256;

struct SocketCleanup {
    path: PathBuf,
    device: u64,
    inode: u64,
}

impl SocketCleanup {
    fn for_bound_socket(path: &Path) -> std::io::Result<Self> {
        let metadata = fs::symlink_metadata(path)?;
        if !metadata.file_type().is_socket() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "bound socket path is not a socket",
            ));
        }
        Ok(Self {
            path: path.to_path_buf(),
            device: metadata.dev(),
            inode: metadata.ino(),
        })
    }
}

impl Drop for SocketCleanup {
    fn drop(&mut self) {
        if let Ok(metadata) = fs::symlink_metadata(&self.path) {
            if metadata.file_type().is_socket()
                && metadata.dev() == self.device
                && metadata.ino() == self.inode
            {
                let _ = fs::remove_file(&self.path);
            }
        }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("intiumd: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut socket_path = None;
    let mut unit_dir = None;
    let mut state_dir = None;
    let mut stop_timeout = Duration::from_secs(10);
    let mut once = false;
    while let Some(argument) = args.next() {
        let mut value = || args.next().ok_or(format!("{argument} requires a value"));
        match argument.as_str() {
            "--socket" => socket_path = Some(PathBuf::from(value()?)),
            "--units" => unit_dir = Some(PathBuf::from(value()?)),
            "--state" => state_dir = Some(PathBuf::from(value()?)),
            "--stop-timeout" => stop_timeout = Duration::from_secs(value()?.parse()?),
            "--once" => once = true,
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            "--version" => {
                println!("INTIUM {}", intium_core::VERSION);
                return Ok(());
            }
            other => return Err(format!("unknown argument '{other}'").into()),
        }
    }
    if std::process::id() == 1 || fs::metadata("/proc/self")?.uid() == 0 {
        return Err("refusing to run as root or PID 1: intiumd is a per-user manager".into());
    }
    let unit_dir = match unit_dir {
        Some(path) => path,
        None => intium_core::paths::unit_dir()?,
    };
    let state_dir = match state_dir {
        Some(path) => path,
        None => intium_core::paths::state_dir()?,
    };
    let socket_path = match socket_path {
        Some(path) => path,
        None => intium_core::paths::socket()?,
    };
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&state_dir)?;

    let stop = Arc::new(AtomicBool::new(false));
    signal_hook::flag::register(SIGTERM, Arc::clone(&stop))?;
    signal_hook::flag::register(SIGINT, Arc::clone(&stop))?;

    remove_stale_socket(&socket_path);
    ensure_socket_path_available(&socket_path)?;
    let listener = UnixListener::bind(&socket_path)?;
    let _cleanup = SocketCleanup::for_bound_socket(&socket_path)?;
    fs::set_permissions(&socket_path, fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    eprintln!("intiumd: listening at {}", socket_path.display());

    let mut supervisor = Supervisor::new(unit_dir, state_dir, stop_timeout);
    supervisor.start_enabled();
    let mut stopping = false;
    loop {
        match listener.accept() {
            Ok((stream, _address)) => {
                let result = stream.set_nonblocking(false).and_then(|()| {
                    handle_client(stream, |request| {
                        stopping |= request == Request::Shutdown;
                        respond(&mut supervisor, request)
                    })
                });
                if let Err(error) = result {
                    eprintln!("intiumd: client request failed: {error}");
                }
                stopping |= once;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error.into()),
        }
        stopping |= stop.load(Ordering::Relaxed);
        if stopping {
            supervisor.shutdown();
        }
        supervisor.tick();
        if stopping && supervisor.idle() {
            return Ok(());
        }
    }
}

fn respond(supervisor: &mut Supervisor, request: Request) -> String {
    let ok = |()| "OK\n".to_owned();
    let result = match request {
        Request::Ping => Ok("PONG\n".to_owned()),
        Request::Version => Ok(format!("INTIUM/{}\n", intium_core::VERSION)),
        Request::Status(None) => {
            Ok("state=running\npid1=false\nprocess_supervision=true\n".to_owned())
        }
        Request::Status(Some(unit)) => supervisor.status(&unit),
        Request::List => Ok(supervisor.list()),
        Request::Start(unit) => supervisor.start(&unit).map(ok),
        Request::Stop(unit) => supervisor.status(&unit).map(|_| {
            supervisor.stop(&unit);
            ok(())
        }),
        Request::Restart(unit) => supervisor.restart(&unit).map(ok),
        Request::Enable(unit) => supervisor.set_enabled(&unit, true).map(ok),
        Request::Disable(unit) => supervisor.set_enabled(&unit, false).map(ok),
        Request::Logs(unit) => supervisor.logs(&unit),
        Request::Reload => Ok(supervisor.reload()),
        Request::Shutdown => Ok("OK\n".to_owned()),
    };
    result.unwrap_or_else(|error| format!("ERR {error}\n"))
}

/// A socket nobody answers on is left over from a crashed daemon.
fn remove_stale_socket(path: &Path) {
    let is_socket = fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_socket());
    let refused = matches!(
        UnixStream::connect(path),
        Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused
    );
    if is_socket && refused {
        let _ = fs::remove_file(path);
    }
}

fn ensure_socket_path_available(path: &Path) -> Result<(), Box<dyn Error>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_socket() => {
            return Err(format!(
                "socket path '{}' already exists; inspect it and remove stale sockets manually",
                path.display()
            )
            .into())
        }
        Ok(_) => {
            return Err(format!("refusing to replace existing path '{}'", path.display()).into())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

fn handle_client(
    mut stream: UnixStream,
    mut answer: impl FnMut(Request) -> String,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut request = Vec::with_capacity(MAX_REQUEST_SIZE + 1);
    (&mut stream)
        .take((MAX_REQUEST_SIZE + 1) as u64)
        .read_to_end(&mut request)?;

    let response = if request.len() > MAX_REQUEST_SIZE {
        "ERR request_too_large\n".to_owned()
    } else if let Ok(request) = std::str::from_utf8(&request) {
        parse_request(request).map_or_else(|| "ERR unknown_command\n".to_owned(), &mut answer)
    } else {
        "ERR invalid_utf8\n".to_owned()
    };
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

fn print_help() {
    println!(
        "INTIUM user service manager\n\
         Usage: intiumd [--units DIR] [--state DIR] [--socket PATH] [--stop-timeout SECONDS] [--once]\n\n\
         Defaults: units ~/.config/intium, state ~/.local/state/intium,\n\
         socket $XDG_RUNTIME_DIR/intium.sock. It runs as your user, is not PID 1\n\
         and must not be installed as /sbin/init."
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_path() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("intiumd-{}-{nonce}.sock", std::process::id()))
    }

    #[test]
    fn refuses_to_replace_regular_files() {
        let path = temporary_path();
        fs::write(&path, b"keep").expect("create regular file");
        assert!(ensure_socket_path_available(&path).is_err());
        assert_eq!(fs::read(&path).expect("file remains"), b"keep");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn cleanup_removes_only_the_socket_it_created() {
        let path = temporary_path();
        let listener = UnixListener::bind(&path).expect("bind socket");
        let cleanup = SocketCleanup::for_bound_socket(&path).expect("capture socket identity");
        drop(listener);
        fs::remove_file(&path).expect("remove original socket");
        fs::write(&path, b"replacement").expect("create replacement file");
        drop(cleanup);
        assert_eq!(
            fs::read(&path).expect("replacement remains"),
            b"replacement"
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn cleanup_removes_original_socket() {
        let path = temporary_path();
        let listener = UnixListener::bind(&path).expect("bind socket");
        let cleanup = SocketCleanup::for_bound_socket(&path).expect("capture socket identity");
        drop(listener);
        drop(cleanup);
        assert!(!path.exists());
    }

    #[test]
    fn handles_a_valid_request() {
        let (mut client, server) = UnixStream::pair().expect("socket pair");
        let server_thread = std::thread::spawn(|| {
            handle_client(server, |_| "PONG\n".to_owned()).expect("handle request")
        });
        client.write_all(b"PING\n").expect("send request");
        client
            .shutdown(std::net::Shutdown::Write)
            .expect("finish request");
        let mut response = String::new();
        client.read_to_string(&mut response).expect("read response");
        server_thread.join().expect("server thread");
        assert_eq!(response, "PONG\n");
    }

    #[test]
    fn rejects_invalid_utf8_requests() {
        let (mut client, server) = UnixStream::pair().expect("socket pair");
        let server_thread = std::thread::spawn(|| {
            handle_client(server, |_| "PONG\n".to_owned()).expect("handle request")
        });
        client.write_all(&[0xff]).expect("send invalid UTF-8");
        client
            .shutdown(std::net::Shutdown::Write)
            .expect("finish request");
        let mut response = String::new();
        client.read_to_string(&mut response).expect("read response");
        server_thread.join().expect("server thread");
        assert_eq!(response, "ERR invalid_utf8\n");
    }

    #[test]
    fn rejects_oversized_requests() {
        let (mut client, server) = UnixStream::pair().expect("socket pair");
        let server_thread = std::thread::spawn(|| {
            handle_client(server, |_| "PONG\n".to_owned()).expect("handle request")
        });
        client
            .write_all(&vec![b'A'; MAX_REQUEST_SIZE + 1])
            .expect("send oversized request");
        let mut response = String::new();
        client.read_to_string(&mut response).expect("read response");
        server_thread.join().expect("server thread");
        assert_eq!(response, "ERR request_too_large\n");
    }
}
