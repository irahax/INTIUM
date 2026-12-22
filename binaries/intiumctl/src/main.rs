//! Command-line interface for validating and planning INTIUM unit files.

use intium_core::graph::UnitGraph;
use intium_core::unit::{parse_unit_file, UnitConfig, ValidationSeverity};
use std::error::Error;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

fn main() {
    if let Err(error) = run() {
        eprintln!("intiumctl: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("--version") | Some("version") => println!("INTIUM {}", intium_core::VERSION),
        Some("validate") => {
            let paths: Vec<PathBuf> = args.map(PathBuf::from).collect();
            if paths.is_empty() {
                return Err("usage: intiumctl validate <unit-file> [unit-file ...]".into());
            }
            validate_files(paths).map_err(|errors| std::io::Error::other(errors.join("; ")))?;
        }
        Some("plan") => {
            let paths: Vec<PathBuf> = args.map(PathBuf::from).collect();
            if paths.is_empty() {
                return Err("usage: intiumctl plan <unit-file> [unit-file ...]".into());
            }
            let batches =
                plan_files(paths).map_err(|errors| std::io::Error::other(errors.join("; ")))?;
            for (index, batch) in batches.iter().enumerate() {
                println!("batch {}: {}", index + 1, batch.join(", "));
            }
        }
        Some("ping") => {
            let path = args.next().unwrap_or_else(|| "/tmp/intium.sock".to_owned());
            if args.next().is_some() {
                return Err("usage: intiumctl ping [unix-socket-path]".into());
            }
            print!("{}", ping_socket(&path)?);
        }
        Some("help") | Some("--help") | Some("-h") | None => print_help(),
        Some(other) => return Err(format!("unknown command: {other}; run intiumctl help").into()),
    }
    Ok(())
}

fn validate_files(paths: Vec<PathBuf>) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    for path in paths {
        match parse_unit_file(&path) {
            Ok(unit) => {
                println!("{}: parsed", unit.id);
                for issue in unit.validate() {
                    let label = match issue.severity {
                        ValidationSeverity::Error => {
                            errors.push(format!("{}: {}", path.display(), issue.message));
                            "error"
                        }
                        ValidationSeverity::Warning => "warning",
                    };
                    if issue.severity == ValidationSeverity::Warning {
                        if issue.line == 0 {
                            eprintln!("{}: {label}: {}", path.display(), issue.message);
                        } else {
                            eprintln!(
                                "{}: {label} at line {}: {}",
                                path.display(),
                                issue.line,
                                issue.message
                            );
                        }
                    }
                }
            }
            Err(error) => errors.push(format!("{}: {error}", path.display())),
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        for error in &errors {
            eprintln!("intiumctl: {error}");
        }
        Err(errors)
    }
}

fn plan_files(paths: Vec<PathBuf>) -> Result<Vec<Vec<String>>, Vec<String>> {
    let mut units: Vec<UnitConfig> = Vec::with_capacity(paths.len());
    let mut errors = Vec::new();
    for path in paths {
        match parse_unit_file(&path) {
            Ok(unit) => {
                for issue in unit.validate() {
                    match issue.severity {
                        ValidationSeverity::Error => {
                            errors.push(format!("{}: {}", path.display(), issue.message));
                        }
                        ValidationSeverity::Warning => {
                            eprintln!(
                                "{}: warning at line {}: {}",
                                path.display(),
                                issue.line,
                                issue.message
                            );
                        }
                    }
                }
                units.push(unit);
            }
            Err(error) => errors.push(format!("{}: {error}", path.display())),
        }
    }
    if !errors.is_empty() {
        for error in &errors {
            eprintln!("intiumctl: {error}");
        }
        return Err(errors);
    }

    let graph = UnitGraph::from_units(units).map_err(|error| vec![error.to_string()])?;
    graph
        .topological_batches()
        .map_err(|error| vec![error.to_string()])
}

fn ping_socket(path: &str) -> Result<String, Box<dyn Error>> {
    let mut stream = UnixStream::connect(path).map_err(|error| {
        std::io::Error::new(
            error.kind(),
            format!("cannot connect to INTIUM socket '{}': {error}", path),
        )
    })?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    stream.write_all(b"PING\n")?;
    stream.shutdown(std::net::Shutdown::Write)?;

    let mut response = Vec::new();
    (&mut stream).take(1025).read_to_end(&mut response)?;
    if response.len() > 1024 {
        return Err("INTIUM socket response exceeds 1024 bytes".into());
    }
    let response = String::from_utf8(response)?;
    if response != "PONG\n" {
        return Err(format!("unexpected INTIUM ping response: {}", response.trim()).into());
    }
    Ok(response)
}

fn print_help() {
    println!(
        "INTIUM development control tool\n\
         Usage:\n\
         intiumctl validate <unit-file> [unit-file ...]\n\
         intiumctl plan <unit-file> [unit-file ...]\n\
         intiumctl ping [unix-socket-path]\n\
         intiumctl version\n\n\
         This prototype does not control system services or replace systemd."
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_directory() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("intiumctl-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).expect("create temporary directory");
        path
    }

    #[test]
    fn validation_collects_errors_from_every_file() {
        let directory = temporary_directory();
        let first = directory.join("first.service");
        let second = directory.join("second.service");
        fs::write(&first, "not a unit line").expect("write first fixture");
        fs::write(&second, "also not a unit line").expect("write second fixture");

        let errors = validate_files(vec![first.clone(), second.clone()])
            .expect_err("both invalid files are reported");
        assert_eq!(errors.len(), 2);
        assert!(errors.iter().any(|error| error.contains("first.service")));
        assert!(errors.iter().any(|error| error.contains("second.service")));

        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn planner_returns_deterministic_dependency_batches() {
        let directory = temporary_directory();
        let base = directory.join("base.target");
        let worker = directory.join("worker.service");
        fs::write(&base, "[Unit]\nDescription=Base\n").expect("write target");
        fs::write(
            &worker,
            "[Unit]\nAfter=base.target\n[Service]\nExecStart=/bin/true\n",
        )
        .expect("write service");

        let batches = plan_files(vec![worker, base]).expect("plan resolves");
        assert_eq!(
            batches,
            vec![
                vec!["base.target".to_owned()],
                vec!["worker.service".to_owned()]
            ]
        );

        let _ = fs::remove_dir_all(directory);
    }
}
