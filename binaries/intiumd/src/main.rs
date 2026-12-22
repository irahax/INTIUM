//! Unprivileged read-only Unix socket daemon for INTIUM development.

use intium_core::protocol::handle_request;
use std::error::Error;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

struct SocketCleanup(PathBuf);
impl Drop for SocketCleanup {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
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
    fs::set_permissions(&socket_path, fs::Permissions::from_mode(0o600))?;
    let _cleanup = SocketCleanup(socket_path.clone());
    eprintln!(
        "INTIUM development IPC listening at {}",
        socket_path.display()
    );
    loop {
        match listener.accept() {
            Ok((stream, _address)) => {
                handle_client(stream)?;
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
    let mut request = String::new();
    (&mut stream).take(4096).read_to_string(&mut request)?;
    let response = handle_request(&request);
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

fn print_help() {
    println!(
        "INTIUM development IPC daemon\n\
         Usage: intiumd [--socket PATH] [--once]\n\n\
         This daemon exposes a read-only development protocol. It is not PID 1,\n\
         does not supervise processes, and must not be installed as /sbin/init."
    );
}
