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
        Some(
            verb @ ("ping" | "list" | "status" | "start" | "stop" | "restart" | "enable"
            | "disable" | "logs" | "reload" | "shutdown"),
        ) => {
            let mut rest: Vec<String> = args.collect();
            let socket = match rest.iter().position(|a| a == "--socket") {
                Some(index) if index + 1 < rest.len() => {
                    let path = rest.remove(index + 1);
                    rest.remove(index);
                    path
                }
                Some(_) => return Err("--socket requires a path".into()),
                // `ping PATH` is the original form and keeps working.
                None if verb == "ping" && rest.len() == 1 => rest.remove(0),
                None => intium_core::paths::socket()?.to_string_lossy().into_owned(),
            };
            if rest.len() > 1 {
                return Err(format!("usage: intiumctl {verb} [unit]").into());
            }
            let mut request = verb.to_ascii_uppercase();
            if let Some(unit) = rest.first() {
                request = format!("{request} {unit}");
            }
            if intium_core::protocol::parse_request(&request).is_none() {
                return Err(format!(
                    "invalid usage of '{verb}' (unit names look like web.service)"
                )
                .into());
            }
            print!("{}", send_request(&socket, &request)?);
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
        return Err(errors);
    }

    let graph = UnitGraph::from_units(units).map_err(|error| vec![error.to_string()])?;
    graph
        .topological_batches()
        .map_err(|error| vec![error.to_string()])
}

fn send_request(path: &str, request: &str) -> Result<String, Box<dyn Error>> {
    const LIMIT: u64 = 1024 * 1024;
    let mut stream = UnixStream::connect(path).map_err(|error| {
        std::io::Error::new(
            error.kind(),
            format!("cannot connect to intiumd at '{path}' (is it running?): {error}"),
        )
    })?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    stream.write_all(format!("{request}\n").as_bytes())?;
    stream.shutdown(std::net::Shutdown::Write)?;

    let mut response = Vec::new();
    (&mut stream).take(LIMIT).read_to_end(&mut response)?;
    let response = String::from_utf8(response)?;
    // Log output is arbitrary text, so only other replies can carry errors.
    match response.strip_prefix("ERR ") {
        Some(error) if !request.starts_with("LOGS ") => Err(error.trim_end().into()),
        _ => Ok(response),
    }
}

fn print_help() {
    println!(
        "INTIUM control tool\n\
         Offline:\n\
         \x20 intiumctl validate <unit-file> [unit-file ...]\n\
         \x20 intiumctl plan <unit-file> [unit-file ...]\n\
         Talking to intiumd (add --socket PATH to override):\n\
         \x20 intiumctl list | status [unit] | logs <unit>\n\
         \x20 intiumctl start | stop | restart <unit>\n\
         \x20 intiumctl enable | disable <unit>\n\
         \x20 intiumctl reload | shutdown | ping | version\n\n\
         INTIUM manages your own user services. It does not replace systemd."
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
