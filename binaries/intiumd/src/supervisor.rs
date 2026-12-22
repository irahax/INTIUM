//! Single-threaded user-level process supervisor.
//!
//! `tick` is called repeatedly by the daemon loop; nothing here blocks.

use intium_core::command::{parse_command, Command};
use intium_core::unit::{
    parse_unit_file, RestartPolicy, ServiceType, UnitConfig, ValidationSeverity,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::PathBuf;
use std::process::{Child, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const START_LIMIT: usize = 5;
const START_LIMIT_WINDOW: Duration = Duration::from_secs(10);
const MIN_RESTART_DELAY: Duration = Duration::from_millis(100);
const LOG_TAIL: u64 = 32 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Inactive,
    /// Start requested; waiting for ordering prerequisites.
    Waiting,
    /// A oneshot command is running.
    Activating,
    Active,
    Stopping,
    /// Waiting for `RestartSec=`.
    Restarting,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StopPhase {
    ExecStop,
    Term,
    Kill,
}

struct Runtime {
    config: UnitConfig,
    state: State,
    child: Option<Child>,
    /// Index of the next `ExecStart=` / `ExecStop=` command.
    step: usize,
    stop_child: Option<Child>,
    phase: StopPhase,
    deadline: Option<Instant>,
    starts: VecDeque<Instant>,
    start_again: bool,
    note: String,
}

impl Runtime {
    fn new(config: UnitConfig) -> Self {
        Self {
            config,
            state: State::Inactive,
            child: None,
            step: 0,
            stop_child: None,
            phase: StopPhase::Term,
            deadline: None,
            starts: VecDeque::new(),
            start_again: false,
            note: String::new(),
        }
    }

    fn set(&mut self, state: State, note: impl Into<String>) {
        self.state = state;
        self.note = note.into();
        eprintln!("intiumd: {} -> {state:?} {}", self.config.id, self.note);
    }

    fn running(&self) -> bool {
        !matches!(self.state, State::Inactive | State::Failed)
    }
}

/// Owns every loaded unit and its processes.
pub struct Supervisor {
    unit_dir: PathBuf,
    state_dir: PathBuf,
    stop_timeout: Duration,
    units: BTreeMap<String, Runtime>,
    broken: BTreeMap<String, String>,
}

impl Supervisor {
    pub fn new(unit_dir: PathBuf, state_dir: PathBuf, stop_timeout: Duration) -> Self {
        let mut supervisor = Self {
            unit_dir,
            state_dir,
            stop_timeout,
            units: BTreeMap::new(),
            broken: BTreeMap::new(),
        };
        supervisor.reload();
        supervisor
    }

    /// Re-read the unit directory. Running units keep their processes and pick
    /// up the new configuration the next time they start.
    pub fn reload(&mut self) -> String {
        let mut found = BTreeMap::new();
        self.broken.clear();
        for entry in fs::read_dir(&self.unit_dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if !(name.ends_with(".service") || name.ends_with(".target")) {
                continue;
            }
            match parse_unit_file(&path) {
                Ok(unit) => {
                    let errors: Vec<String> = unit
                        .validate()
                        .into_iter()
                        .filter(|issue| issue.severity == ValidationSeverity::Error)
                        .map(|issue| issue.message)
                        .collect();
                    if errors.is_empty() {
                        found.insert(name, unit);
                    } else {
                        self.broken.insert(name, errors.join("; "));
                    }
                }
                Err(error) => {
                    self.broken.insert(name, error.to_string());
                }
            }
        }
        self.units
            .retain(|name, unit| unit.running() || found.contains_key(name));
        for (name, config) in found {
            match self.units.get_mut(&name) {
                Some(unit) => unit.config = config,
                None => {
                    self.units.insert(name, Runtime::new(config));
                }
            }
        }
        format!("loaded={} broken={}\n", self.units.len(), self.broken.len())
    }

    fn lookup(&self, name: &str) -> Result<&Runtime, String> {
        self.units
            .get(name)
            .ok_or_else(|| match self.broken.get(name) {
                Some(reason) => format!("{name} cannot be loaded: {reason}"),
                None => format!("unit {name} not found in {}", self.unit_dir.display()),
            })
    }

    /// Refuse configurations this manager would silently run differently.
    fn check_supported(unit: &UnitConfig) -> Result<(), String> {
        let id = &unit.id;
        let Some(service) = &unit.service else {
            return Ok(());
        };
        if !matches!(
            service.service_type,
            ServiceType::Simple | ServiceType::Exec | ServiceType::OneShot
        ) {
            return Err(format!(
                "{id}: Type={:?} is not supported",
                service.service_type
            ));
        }
        if service.user.is_some() || service.group.is_some() {
            return Err(format!(
                "{id}: User=/Group= are not supported by a user manager"
            ));
        }
        for line in service.exec_start.iter().chain(&service.exec_stop) {
            parse_command(line).map_err(|error| format!("{id}: {error}"))?;
        }
        Ok(())
    }

    /// The unit plus everything it pulls in.
    fn closure(&self, name: &str) -> Result<BTreeSet<String>, String> {
        let mut set = BTreeSet::new();
        let mut queue = vec![name.to_owned()];
        while let Some(name) = queue.pop() {
            if set.contains(&name) {
                continue;
            }
            let unit = &self.lookup(&name)?.config;
            Self::check_supported(unit)?;
            queue.extend(unit.requires.iter().chain(&unit.binds_to).cloned());
            queue.extend(
                unit.wants
                    .iter()
                    .filter(|wanted| self.units.contains_key(*wanted))
                    .cloned(),
            );
            set.insert(name);
        }
        Ok(set)
    }

    /// Units that must finish starting before `name` may start.
    fn prerequisites(&self, name: &str) -> Vec<&str> {
        self.units
            .iter()
            .filter(|(other, unit)| {
                unit.config.before.iter().any(|before| before == name)
                    || self.units[name].config.after.contains(other)
            })
            .map(|(other, _)| other.as_str())
            .collect()
    }

    fn check_cycles(&self, set: &BTreeSet<String>) -> Result<(), String> {
        let mut left = set.clone();
        while !left.is_empty() {
            let ready: Vec<String> = left
                .iter()
                .filter(|name| !self.prerequisites(name).iter().any(|p| left.contains(*p)))
                .cloned()
                .collect();
            if ready.is_empty() {
                let names: Vec<&str> = left.iter().map(String::as_str).collect();
                return Err(format!("ordering cycle among {}", names.join(", ")));
            }
            for name in ready {
                left.remove(&name);
            }
        }
        Ok(())
    }

    fn conflicting(&self, name: &str) -> Vec<String> {
        self.units
            .iter()
            .filter(|(other, unit)| {
                unit.config.conflicts.iter().any(|c| c == name)
                    || self.units[name].config.conflicts.contains(other)
            })
            .map(|(other, _)| other.clone())
            .collect()
    }

    pub fn start(&mut self, name: &str) -> Result<(), String> {
        let set = self.closure(name)?;
        self.check_cycles(&set)?;
        let conflicts: BTreeSet<String> = set.iter().flat_map(|n| self.conflicting(n)).collect();
        if let Some(clash) = conflicts.iter().find(|c| set.contains(*c)) {
            return Err(format!(
                "{clash} conflicts with another unit in the same request"
            ));
        }
        for other in &conflicts {
            self.stop(other);
        }
        for name in set {
            let unit = self.units.get_mut(&name).expect("closure is loaded");
            match unit.state {
                State::Inactive | State::Failed => {
                    unit.starts.clear();
                    unit.set(State::Waiting, "");
                }
                State::Stopping => unit.start_again = true,
                _ => {}
            }
        }
        Ok(())
    }

    /// Stop a unit and everything that requires it.
    pub fn stop(&mut self, name: &str) {
        let mut queue = vec![name.to_owned()];
        let mut seen = BTreeSet::new();
        while let Some(name) = queue.pop() {
            if !seen.insert(name.clone()) {
                continue;
            }
            for (other, unit) in &self.units {
                let c = &unit.config;
                if [&c.requires, &c.binds_to, &c.part_of]
                    .iter()
                    .any(|list| list.contains(&name))
                {
                    queue.push(other.clone());
                }
            }
        }
        for name in seen {
            self.stop_one(&name);
        }
    }

    fn stop_one(&mut self, name: &str) {
        let timeout = self.stop_timeout;
        let Some(unit) = self.units.get_mut(name) else {
            return;
        };
        unit.start_again = false;
        match unit.state {
            State::Inactive | State::Stopping => {}
            State::Failed | State::Waiting | State::Restarting => unit.set(State::Inactive, ""),
            State::Active | State::Activating => {
                unit.set(State::Stopping, "");
                unit.step = 0;
                unit.phase = StopPhase::ExecStop;
                unit.deadline = Some(Instant::now() + timeout);
            }
        }
    }

    pub fn restart(&mut self, name: &str) -> Result<(), String> {
        self.closure(name)?;
        let running: Vec<String> = self
            .units
            .iter()
            .filter(|(_, unit)| unit.running())
            .map(|(other, _)| other.clone())
            .collect();
        self.stop(name);
        self.start(name)?;
        // Bring back whatever the stop took down with it.
        for other in running {
            let state = self.units[&other].state;
            if matches!(state, State::Stopping | State::Inactive) {
                self.start(&other)?;
            }
        }
        Ok(())
    }

    pub fn shutdown(&mut self) {
        let names: Vec<String> = self.units.keys().cloned().collect();
        for name in names {
            self.stop_one(&name);
        }
    }

    pub fn idle(&self) -> bool {
        self.units.values().all(|unit| !unit.running())
    }

    /// Advance every unit by at most one step.
    pub fn tick(&mut self) {
        let names: Vec<String> = self.units.keys().cloned().collect();
        for name in &names {
            match self.units[name].state {
                State::Waiting => self.tick_waiting(name),
                State::Activating | State::Active => self.tick_running(name),
                State::Stopping => self.tick_stopping(name),
                State::Restarting => {
                    let unit = self.units.get_mut(name).expect("listed");
                    if unit.deadline.is_some_and(|d| Instant::now() >= d) {
                        unit.set(State::Waiting, "");
                    }
                }
                State::Inactive | State::Failed => {}
            }
        }
    }

    fn tick_waiting(&mut self, name: &str) {
        let busy = |n: &str| {
            self.units.get(n).is_some_and(|u| {
                matches!(
                    u.state,
                    State::Waiting | State::Activating | State::Stopping | State::Restarting
                )
            })
        };
        // Order after anything still starting or stopping, and wait for conflicts to exit.
        if self.prerequisites(name).iter().any(|p| busy(p))
            || self
                .conflicting(name)
                .iter()
                .any(|c| self.units[c].state == State::Stopping)
        {
            return;
        }
        let config = &self.units[name].config;
        let missing = config
            .requires
            .iter()
            .chain(&config.binds_to)
            .find(|dep| {
                self.units
                    .get(*dep)
                    .map_or(true, |u| u.state == State::Failed)
            })
            .cloned();
        if let Some(dependency) = missing {
            // Like the start limit, this runs nothing, so it must not trigger
            // OnFailure= handlers that could bounce the failure back forever.
            unit_failed(
                self.units.get_mut(name),
                format!("dependency {dependency} failed"),
            );
            return;
        }
        let unit = self.units.get_mut(name).expect("listed");
        let Some(service) = unit.config.service.clone() else {
            unit.set(State::Active, "");
            return;
        };
        let now = Instant::now();
        unit.starts
            .retain(|t| now.duration_since(*t) < START_LIMIT_WINDOW);
        if unit.starts.len() >= START_LIMIT {
            unit.set(State::Failed, "start limit hit");
            return;
        }
        unit.starts.push_back(now);
        unit.step = 0;
        let state = if service.service_type == ServiceType::OneShot {
            State::Activating
        } else {
            State::Active
        };
        match self.spawn(name, &service.exec_start[0]) {
            Ok(child) => {
                let unit = self.units.get_mut(name).expect("listed");
                let note = format!("pid={}", child.id());
                unit.child = Some(child);
                unit.set(state, note);
            }
            Err(error) => self.fail(name, error),
        }
    }

    fn spawn(&self, name: &str, line: &str) -> Result<Child, String> {
        let command: Command = parse_command(line)?;
        let service = self.units[name]
            .config
            .service
            .as_ref()
            .ok_or("not a service")?;
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.log_path(name))
            .map_err(|e| format!("cannot open log: {e}"))?;
        let errors = log
            .try_clone()
            .map_err(|e| format!("cannot open log: {e}"))?;
        let mut process = std::process::Command::new(&command.argv[0]);
        process
            .args(&command.argv[1..])
            .envs(service.environment.iter().filter_map(|e| e.split_once('=')))
            .stdin(Stdio::null())
            .stdout(log)
            .stderr(errors)
            .process_group(0);
        if let Some(directory) = &service.working_directory {
            process.current_dir(directory);
        }
        process
            .spawn()
            .map_err(|e| format!("cannot execute {}: {e}", command.argv[0]))
    }

    fn fail(&mut self, name: &str, reason: String) {
        let unit = self.units.get_mut(name).expect("listed");
        unit.set(State::Failed, reason);
        for handler in unit.config.on_failure.clone() {
            // Keep the handler's start history, so handlers that fail into
            // each other still reach the start limit.
            let history = self.units.get(&handler).map(|u| u.starts.clone());
            if let Err(error) = self.start(&handler) {
                eprintln!("intiumd: OnFailure={handler}: {error}");
            }
            if let (Some(history), Some(unit)) = (history, self.units.get_mut(&handler)) {
                unit.starts = history;
            }
        }
    }

    fn tick_running(&mut self, name: &str) {
        let unit = self.units.get_mut(name).expect("listed");
        let Some(child) = unit.child.as_mut() else {
            return;
        };
        let status = match child.try_wait() {
            Ok(Some(status)) => status,
            _ => return,
        };
        // Leftover members of the group must not outlive the main process.
        signal_group(child.id(), "KILL");
        unit.child = None;
        let Some(service) = unit.config.service.clone() else {
            return;
        };
        let line = &service.exec_start[unit.step];
        let success = status.success() || parse_command(line).is_ok_and(|c| c.ignore_failure);
        let oneshot = service.service_type == ServiceType::OneShot;
        if oneshot && success && unit.step + 1 < service.exec_start.len() {
            unit.step += 1;
            let next = service.exec_start[unit.step].clone();
            match self.spawn(name, &next) {
                Ok(child) => self.units.get_mut(name).expect("listed").child = Some(child),
                Err(error) => self.fail(name, error),
            }
            return;
        }
        let abnormal = status.signal().is_some();
        let again = match service.restart {
            RestartPolicy::No | RestartPolicy::OnWatchdog => false,
            RestartPolicy::OnSuccess => success,
            RestartPolicy::OnFailure => !success,
            RestartPolicy::OnAbnormal | RestartPolicy::OnAbort => abnormal,
            RestartPolicy::Always => true,
        };
        let note = describe(status);
        if again {
            unit.deadline = Some(Instant::now() + service.restart_sec.max(MIN_RESTART_DELAY));
            unit.set(State::Restarting, note);
        } else if !success {
            self.fail(name, note);
        } else if oneshot && service.remain_after_exit {
            unit.set(State::Active, "exited");
        } else {
            unit.set(State::Inactive, note);
        }
        // Units bound to this one stop with it.
        if self.units[name].state != State::Active {
            let bound: Vec<String> = self
                .units
                .iter()
                .filter(|(_, u)| u.config.binds_to.iter().any(|b| b == name))
                .map(|(n, _)| n.clone())
                .collect();
            for other in bound {
                self.stop(&other);
            }
        }
    }

    fn tick_stopping(&mut self, name: &str) {
        // Reverse ordering: units started after this one stop first.
        let later_still_stopping = self.units.keys().any(|other| {
            self.units[other].state == State::Stopping && self.prerequisites(other).contains(&name)
        });
        if later_still_stopping && self.units[name].phase == StopPhase::ExecStop {
            return;
        }
        let timeout = self.stop_timeout;
        let unit = self.units.get_mut(name).expect("listed");
        let expired = unit.deadline.is_some_and(|d| Instant::now() >= d);
        if unit.phase == StopPhase::ExecStop {
            if let Some(helper) = unit.stop_child.as_mut() {
                match helper.try_wait() {
                    Ok(None) if !expired => return,
                    Ok(None) => {
                        signal_group(helper.id(), "KILL");
                        let _ = helper.wait();
                    }
                    _ => {}
                }
                unit.stop_child = None;
            }
            let next = unit
                .config
                .service
                .as_ref()
                .and_then(|s| s.exec_stop.get(unit.step).cloned());
            if let (Some(line), false) = (next, expired) {
                unit.step += 1;
                match self.spawn(name, &line) {
                    Ok(helper) => {
                        self.units.get_mut(name).expect("listed").stop_child = Some(helper);
                    }
                    Err(error) => eprintln!("intiumd: {name}: ExecStop: {error}"),
                }
                return;
            }
            unit.phase = StopPhase::Term;
            unit.deadline = Some(Instant::now() + timeout);
            if let Some(child) = &unit.child {
                signal_group(child.id(), "TERM");
            }
            return;
        }
        if let Some(child) = unit.child.as_mut() {
            match child.try_wait() {
                Ok(None) => {
                    if expired && unit.phase == StopPhase::Term {
                        unit.phase = StopPhase::Kill;
                        signal_group(child.id(), "KILL");
                    }
                    return;
                }
                _ => signal_group(child.id(), "KILL"),
            }
            unit.child = None;
        }
        unit.set(State::Inactive, "stopped");
        if unit.start_again {
            unit.start_again = false;
            unit.set(State::Waiting, "");
        }
    }

    fn log_path(&self, name: &str) -> PathBuf {
        self.state_dir.join(format!("{name}.log"))
    }

    pub fn logs(&self, name: &str) -> Result<String, String> {
        self.lookup(name)?;
        let Ok(mut file) = fs::File::open(self.log_path(name)) else {
            return Ok(String::new());
        };
        let length = file.metadata().map_err(|e| e.to_string())?.len();
        file.seek(SeekFrom::Start(length.saturating_sub(LOG_TAIL)))
            .map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        file.take(LOG_TAIL)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn enabled_path(&self) -> PathBuf {
        self.state_dir.join("enabled")
    }

    pub fn enabled(&self) -> BTreeSet<String> {
        fs::read_to_string(self.enabled_path())
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    pub fn set_enabled(&mut self, name: &str, on: bool) -> Result<(), String> {
        let mut set = self.enabled();
        if on {
            self.lookup(name)?;
            set.insert(name.to_owned());
        } else {
            set.remove(name);
        }
        let text: String = set.iter().map(|n| format!("{n}\n")).collect();
        let temporary = self.state_dir.join("enabled.tmp");
        fs::write(&temporary, text)
            .and_then(|()| fs::rename(&temporary, self.enabled_path()))
            .map_err(|e| e.to_string())
    }

    pub fn start_enabled(&mut self) {
        for name in self.enabled() {
            if let Err(error) = self.start(&name) {
                eprintln!("intiumd: enabled unit {name}: {error}");
            }
        }
    }

    pub fn list(&self) -> String {
        let enabled = self.enabled();
        let mut text = String::new();
        for (name, unit) in &self.units {
            let flag = if enabled.contains(name) {
                "enabled"
            } else {
                "-"
            };
            let state = format!("{:?}", unit.state).to_lowercase();
            text.push_str(&format!("{name}\t{state}\t{flag}\n"));
        }
        for name in self.broken.keys() {
            text.push_str(&format!("{name}\tbroken\t-\n"));
        }
        text
    }

    pub fn status(&self, name: &str) -> Result<String, String> {
        let unit = self.lookup(name)?;
        let mut text = format!(
            "unit={name}\nstate={}\n",
            format!("{:?}", unit.state).to_lowercase()
        );
        if let Some(description) = &unit.config.description {
            text.push_str(&format!("description={description}\n"));
        }
        if let Some(child) = &unit.child {
            text.push_str(&format!("pid={}\n", child.id()));
        }
        if !unit.note.is_empty() {
            text.push_str(&format!("note={}\n", unit.note));
        }
        for issue in unit.config.validate() {
            text.push_str(&format!("warning={}\n", issue.message));
        }
        Ok(text)
    }
}

fn unit_failed(unit: Option<&mut Runtime>, reason: String) {
    if let Some(unit) = unit {
        unit.set(State::Failed, reason);
    }
}

fn describe(status: ExitStatus) -> String {
    match (status.code(), status.signal()) {
        (Some(code), _) => format!("exit status {code}"),
        (None, Some(signal)) => format!("killed by signal {signal}"),
        _ => "ended".to_owned(),
    }
}

/// Signal a whole process group through `kill(1)`, which keeps this crate free
/// of `unsafe`.
fn signal_group(pgid: u32, signal: &str) {
    let _ = std::process::Command::new("kill")
        .args(["-s", signal, "--", &format!("-{pgid}")])
        .stderr(Stdio::null())
        .status();
}
