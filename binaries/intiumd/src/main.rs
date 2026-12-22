//! Unprivileged read-only Unix socket daemon for INTIUM development.

use intium_core::protocol::handle_request;
use std::error::Error;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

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
    let mut socket_path = PathBuf::from("/tmp/intium.sock");
    let mut once = false;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--socket" => {
                socket_path = PathBuf::from(args.next().ok_or("--socket requires a path")?)
            }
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
    ensure_socket_path_available(&socket_path)?;
    let listener = UnixListener::bind(&socket_path)?;
    let _cleanup = SocketCleanup::for_bound_socket(&socket_path)?;
    fs::set_permissions(&socket_path, fs::Permissions::from_mode(0o600))?;
    eprintln!(
        "INTIUM development IPC listening at {}",
        socket_path.display()
    );
    loop {
        match listener.accept() {
            Ok((stream, _address)) => {
                if let Err(error) = handle_client(stream) {
                    eprintln!("intiumd: client request failed: {error}");
                }
                if once {
                    break;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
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

fn handle_client(mut stream: UnixStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut request = Vec::with_capacity(MAX_REQUEST_SIZE + 1);
    (&mut stream)
        .take((MAX_REQUEST_SIZE + 1) as u64)
        .read_to_end(&mut request)?;

    let response = if request.len() > MAX_REQUEST_SIZE {
        "ERR request_too_large\n".to_owned()
    } else if let Ok(request) = std::str::from_utf8(&request) {
        handle_request(request)
    } else {
        "ERR invalid_utf8\n".to_owned()
    };
    stream.write_all(response.as_bytes())?;
    stream.flush()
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
        let server_thread = std::thread::spawn(|| handle_client(server).expect("handle request"));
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
        let server_thread = std::thread::spawn(|| handle_client(server).expect("handle request"));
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
        let server_thread = std::thread::spawn(|| handle_client(server).expect("handle request"));
        client
            .write_all(&vec![b'A'; MAX_REQUEST_SIZE + 1])
            .expect("send oversized request");
        let mut response = String::new();
        client.read_to_string(&mut response).expect("read response");
        server_thread.join().expect("server thread");
        assert_eq!(response, "ERR request_too_large\n");
    }
}

fn print_help() {
    println!(
        "INTIUM development IPC daemon\n\
         Usage: intiumd [--socket PATH] [--once]\n\n\
         This daemon exposes a read-only development protocol. It is not PID 1,\n\
         does not supervise processes, and must not be installed as /sbin/init."
    );
}
