//! Drive a real daemon that runs real processes.

use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

struct Daemon {
    root: PathBuf,
    child: Child,
}

impl Daemon {
    fn start(units: &[(&str, &str)], enabled: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "intium-e2e-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("units")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        for (name, body) in units {
            let body = body.replace("@ROOT@", root.to_str().unwrap());
            fs::write(root.join("units").join(name), body).unwrap();
        }
        fs::write(root.join("state/enabled"), enabled).unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_intiumd"))
            .args(["--stop-timeout", "1", "--units"])
            .arg(root.join("units"))
            .arg("--state")
            .arg(root.join("state"))
            .arg("--socket")
            .arg(root.join("sock"))
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let daemon = Self { root, child };
        daemon.wait_for(|| UnixStream::connect(daemon.root.join("sock")).is_ok());
        daemon
    }

    fn send(&self, request: &str) -> String {
        let mut stream = UnixStream::connect(self.root.join("sock")).unwrap();
        writeln!(stream, "{request}").unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }

    fn wait_for(&self, condition: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while !condition() {
            assert!(Instant::now() < end, "timed out");
            sleep(Duration::from_millis(25));
        }
    }

    fn wait_state(&self, unit: &str, state: &str) {
        self.wait_for(|| {
            self.send(&format!("STATUS {unit}"))
                .contains(&format!("state={state}\n"))
        });
    }

    fn pid(&self, unit: &str) -> u32 {
        let status = self.send(&format!("STATUS {unit}"));
        let line = status.lines().find_map(|l| l.strip_prefix("pid="));
        line.expect("running unit has a pid").parse().unwrap()
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = Command::new("kill")
            .arg(self.child.id().to_string())
            .status();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn alive(pid: u32) -> bool {
    // A zombie no longer runs anything.
    fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| !stat.contains(") Z "))
}

const SLEEPER: &str = "[Service]\nExecStart=/bin/sleep 60\n";

#[test]
fn starts_in_order_logs_output_and_stops_dependents() {
    let daemon = Daemon::start(
        &[
            (
                "prepare.service",
                "[Service]\nType=oneshot\nRemainAfterExit=yes\nExecStart=/bin/sh -c 'sleep 0.3; echo ready > @ROOT@/flag'\n",
            ),
            (
                "app.service",
                "[Unit]\nRequires=prepare.service\nAfter=prepare.service\n[Service]\nEnvironment=\"GREETING=hello world\"\nExecStart=/bin/sh -c 'cat @ROOT@/flag; echo \"$GREETING\"; exec sleep 60'\n",
            ),
        ],
        "",
    );
    assert_eq!(daemon.send("START app.service"), "OK\n");
    daemon.wait_state("app.service", "active");
    daemon.wait_for(|| daemon.send("LOGS app.service") == "ready\nhello world\n");
    let pid = daemon.pid("app.service");
    assert_eq!(daemon.send("STOP prepare.service"), "OK\n");
    daemon.wait_state("app.service", "inactive");
    daemon.wait_state("prepare.service", "inactive");
    assert!(!alive(pid));
}

#[test]
fn restarts_crashed_services_until_the_start_limit() {
    let daemon = Daemon::start(
        &[(
            "crash.service",
            "[Service]\nRestart=on-failure\nExecStart=/bin/sh -c 'echo run; exit 3'\n",
        )],
        "",
    );
    daemon.send("START crash.service");
    daemon.wait_state("crash.service", "failed");
    assert!(daemon.send("STATUS crash.service").contains("start limit"));
    assert_eq!(daemon.send("LOGS crash.service"), "run\n".repeat(5));
}

#[test]
fn kills_the_whole_group_even_when_sigterm_is_ignored() {
    let daemon = Daemon::start(
        &[(
            "stubborn.service",
            "[Service]\nExecStart=/bin/sh -c 'trap \"\" TERM; sleep 60 & echo $!; wait'\n",
        )],
        "",
    );
    daemon.send("START stubborn.service");
    daemon.wait_for(|| daemon.send("LOGS stubborn.service").ends_with('\n'));
    let grandchild: u32 = daemon.send("LOGS stubborn.service").trim().parse().unwrap();
    daemon.send("STOP stubborn.service");
    daemon.wait_state("stubborn.service", "inactive");
    daemon.wait_for(|| !alive(grandchild));
}

#[test]
fn enabled_units_boot_with_the_daemon_and_die_with_it() {
    let mut daemon = Daemon::start(&[("worker.service", SLEEPER)], "worker.service\n");
    daemon.wait_state("worker.service", "active");
    let pid = daemon.pid("worker.service");
    let _ = Command::new("kill")
        .arg(daemon.child.id().to_string())
        .status();
    assert!(daemon.child.wait().unwrap().success());
    assert!(!alive(pid));
    assert!(!daemon.root.join("sock").exists());
}

#[test]
fn conflicts_reload_and_errors() {
    let daemon = Daemon::start(
        &[
            ("a.service", SLEEPER),
            (
                "b.service",
                "[Unit]\nConflicts=a.service\n[Service]\nExecStart=/bin/sleep 60\n",
            ),
            (
                "root.service",
                "[Service]\nUser=root\nExecStart=/bin/true\n",
            ),
            (
                "x.service",
                "[Unit]\nAfter=y.service\nWants=y.service\n[Service]\nExecStart=/bin/true\n",
            ),
            (
                "y.service",
                "[Unit]\nAfter=x.service\n[Service]\nExecStart=/bin/true\n",
            ),
            (
                "missing.service",
                "[Service]\nExecStart=/nonexistent/program\n",
            ),
        ],
        "",
    );
    daemon.send("START a.service");
    daemon.wait_state("a.service", "active");
    daemon.send("START b.service");
    daemon.wait_state("b.service", "active");
    daemon.wait_state("a.service", "inactive");
    assert!(daemon.send("START root.service").starts_with("ERR"));
    assert!(daemon.send("START x.service").contains("cycle"));
    assert!(daemon.send("START nothing.service").contains("not found"));
    daemon.send("START missing.service");
    daemon.wait_state("missing.service", "failed");
    fs::write(daemon.root.join("units/new.service"), SLEEPER).unwrap();
    assert!(daemon.send("RELOAD").starts_with("loaded=7"));
    assert!(daemon.send("LIST").contains("new.service\tinactive"));
}

#[test]
fn restart_brings_dependents_back_and_failure_handlers_cannot_loop() {
    let daemon = Daemon::start(
        &[
            ("base.service", SLEEPER),
            (
                "top.service",
                "[Unit]\nRequires=base.service\nAfter=base.service\n[Service]\nExecStart=/bin/sleep 60\n",
            ),
            (
                "loop.service",
                "[Unit]\nOnFailure=loop.service\n[Service]\nExecStart=/bin/sh -c 'echo run; exit 1'\n",
            ),
        ],
        "",
    );
    daemon.send("START top.service");
    daemon.wait_state("top.service", "active");
    let (base, top) = (daemon.pid("base.service"), daemon.pid("top.service"));
    daemon.send("RESTART base.service");
    daemon.wait_for(|| !alive(base) && !alive(top));
    daemon.wait_state("top.service", "active");
    assert_ne!(daemon.pid("top.service"), top);

    daemon.send("START loop.service");
    daemon.wait_state("loop.service", "failed");
    daemon.wait_for(|| daemon.send("STATUS loop.service").contains("start limit"));
    assert_eq!(daemon.send("LOGS loop.service"), "run\n".repeat(5));
}
