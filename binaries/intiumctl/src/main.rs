//! Command-line interface for validating and planning INTIUM unit files.

use intium_core::graph::UnitGraph;
use intium_core::unit::{parse_unit_file, ValidationSeverity};
use std::error::Error;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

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
            let mut failed = false;
            for path in paths {
                let unit = parse_unit_file(&path)?;
                println!("{}: parsed", unit.id);
                for issue in unit.validate() {
                    let label = match issue.severity {
                        ValidationSeverity::Error => {
                            failed = true;
                            "error"
                        }
                        ValidationSeverity::Warning => "warning",
                    };
                    if issue.line == 0 {
                        println!("  {label}: {}", issue.message);
                    } else {
                        println!("  {label} at line {}: {}", issue.line, issue.message);
                    }
                }
            }
            if failed {
                return Err("one or more units failed validation".into());
            }
        }
        Some("plan") => {
            let paths: Vec<PathBuf> = args.map(PathBuf::from).collect();
            if paths.is_empty() {
                return Err("usage: intiumctl plan <unit-file> [unit-file ...]".into());
            }
            let mut units = Vec::with_capacity(paths.len());
            for path in paths {
                let unit = parse_unit_file(&path)?;
                for issue in unit.validate() {
                    match issue.severity {
                        ValidationSeverity::Error => {
                            return Err(format!(
                                "unit '{}' failed validation: {}",
                                unit.id, issue.message
                            )
                            .into())
                        }
                        ValidationSeverity::Warning => {
                            eprintln!("warning: unit '{}': {}", unit.id, issue.message)
                        }
                    }
                }
                units.push(unit);
            }
            let graph = UnitGraph::from_units(units)?;
            for (index, batch) in graph.topological_batches()?.iter().enumerate() {
                println!("batch {}: {}", index + 1, batch.join(", "));
            }
        }
        Some("ping") => {
            let path = args.next().unwrap_or_else(|| "/tmp/intium.sock".to_owned());
            let mut stream = UnixStream::connect(&path)?;
            stream.write_all(b"PING\n")?;
            stream.shutdown(std::net::Shutdown::Write)?;
            let mut response = String::new();
            stream.read_to_string(&mut response)?;
            print!("{response}");
        }
        Some("help") | Some("--help") | Some("-h") | None => print_help(),
        Some(other) => return Err(format!("unknown command: {other}; run intiumctl help").into()),
    }
    Ok(())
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
