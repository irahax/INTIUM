//! Conservative parser for a documented subset of systemd-style unit files.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::path::PathBuf;
use std::time::Duration;

/// Unit categories recognized by the parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnitKind {
    /// Service process or one-shot task.
    Service,
    /// Logical synchronization target.
    Target,
    /// Socket activation definition (not activated).
    Socket,
    /// Timer activation definition (not activated).
    Timer,
    /// Path activation definition (not activated).
    Path,
    /// Filesystem mount definition (not mounted).
    Mount,
    /// Automount definition (not activated).
    Automount,
    /// Swap definition (not activated).
    Swap,
    /// Resource-control slice definition (not enforced).
    Slice,
    /// Externally created process scope (not managed).
    Scope,
    /// Device unit name (device management is absent).
    Device,
}

impl UnitKind {
    /// Infer a unit kind from its filename suffix.
    pub fn from_name(name: &str) -> Option<Self> {
        let (stem, suffix) = name.rsplit_once('.')?;
        if stem.is_empty()
            || stem.chars().any(|character| {
                character.is_whitespace()
                    || character.is_control()
                    || character == '/'
                    || character == '\\'
            })
        {
            return None;
        }
        match suffix {
            "service" => Some(Self::Service),
            "target" => Some(Self::Target),
            "socket" => Some(Self::Socket),
            "timer" => Some(Self::Timer),
            "path" => Some(Self::Path),
            "mount" => Some(Self::Mount),
            "automount" => Some(Self::Automount),
            "swap" => Some(Self::Swap),
            "slice" => Some(Self::Slice),
            "scope" => Some(Self::Scope),
            "device" => Some(Self::Device),
            _ => None,
        }
    }
}

/// Startup semantics declared by a service unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceType {
    /// Starts after a successful spawn (execution is not implemented).
    Simple,
    /// Exec-style startup (execution is not implemented).
    Exec,
    /// Waits for a configured command to exit successfully.
    OneShot,
    /// Daemonizes itself; forking detection is absent.
    Forking,
    /// D-Bus name acquisition; not implemented.
    Dbus,
    /// sd_notify readiness; not implemented.
    Notify,
    /// Deferred startup; not implemented.
    Idle,
}

/// Service restart policy syntax recognized by the parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestartPolicy {
    /// Never restart automatically.
    No,
    /// Restart after a clean exit.
    OnSuccess,
    /// Restart after a non-zero exit.
    OnFailure,
    /// Restart after an abnormal termination.
    OnAbnormal,
    /// Restart after a signal or core dump.
    OnAbort,
    /// Restart after watchdog expiry.
    OnWatchdog,
    /// Always restart.
    Always,
}

/// Service-specific settings accepted by this parser version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceConfig {
    /// Parsed service startup type.
    pub service_type: ServiceType,
    /// Raw ExecStart command lines; never executed by this crate.
    pub exec_start: Vec<String>,
    /// Raw ExecStop command lines.
    pub exec_stop: Vec<String>,
    /// Parsed restart policy.
    pub restart: RestartPolicy,
    /// Restart delay.
    pub restart_sec: Duration,
    /// Optional account name requested by the unit.
    pub user: Option<String>,
    /// Optional group name requested by the unit.
    pub group: Option<String>,
    /// Optional working directory.
    pub working_directory: Option<PathBuf>,
    /// Environment assignments retained as KEY=VALUE strings.
    pub environment: Vec<String>,
    /// Whether a successful one-shot service should remain active.
    pub remain_after_exit: bool,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            service_type: ServiceType::Simple,
            exec_start: Vec::new(),
            exec_stop: Vec::new(),
            restart: RestartPolicy::No,
            restart_sec: Duration::ZERO,
            user: None,
            group: None,
            working_directory: None,
            environment: Vec::new(),
            remain_after_exit: false,
        }
    }
}

/// Directives understood by the Install section.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstallConfig {
    /// Target units that should pull this unit in when enabled.
    pub wanted_by: Vec<String>,
    /// Target units that should require this unit when enabled.
    pub required_by: Vec<String>,
    /// Additional names for this unit.
    pub aliases: Vec<String>,
    /// Additional units associated with this unit.
    pub also: Vec<String>,
    /// Default template instance.
    pub default_instance: Option<String>,
}

/// A directive retained but not implemented by this parser version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedDirective {
    /// Source section name.
    pub section: String,
    /// Directive key.
    pub key: String,
    /// Original value.
    pub value: String,
    /// One-based source line.
    pub line: usize,
}

/// Parsed representation of a supported subset of a systemd unit file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitConfig {
    /// Unit filename, including its suffix.
    pub id: String,
    /// Kind inferred from the filename.
    pub kind: UnitKind,
    /// Optional human-readable description.
    pub description: Option<String>,
    /// Hard requirement relations. They do not imply ordering.
    pub requires: Vec<String>,
    /// Weak requirement relations. They do not imply ordering.
    pub wants: Vec<String>,
    /// Binding dependency relations.
    pub binds_to: Vec<String>,
    /// Propagated stop/restart relations.
    pub part_of: Vec<String>,
    /// Mutual-exclusion relations.
    pub conflicts: Vec<String>,
    /// Ordering prerequisites: each listed unit is ordered before this unit.
    pub after: Vec<String>,
    /// Units ordered after this unit.
    pub before: Vec<String>,
    /// Units requested after this unit fails.
    pub on_failure: Vec<String>,
    /// Optional service-specific settings.
    pub service: Option<ServiceConfig>,
    /// Enablement metadata.
    pub install: InstallConfig,
    /// Directives preserved but not interpreted.
    pub unsupported: Vec<UnsupportedDirective>,
    /// Source path, populated by file-loading callers when desired.
    pub source: Option<PathBuf>,
}

impl UnitConfig {
    fn new(id: String, kind: UnitKind) -> Self {
        Self {
            id,
            kind,
            description: None,
            requires: Vec::new(),
            wants: Vec::new(),
            binds_to: Vec::new(),
            part_of: Vec::new(),
            conflicts: Vec::new(),
            after: Vec::new(),
            before: Vec::new(),
            on_failure: Vec::new(),
            service: (kind == UnitKind::Service).then(ServiceConfig::default),
            install: InstallConfig::default(),
            unsupported: Vec::new(),
            source: None,
        }
    }

    /// Return validation findings without changing the parsed unit.
    pub fn validate(&self) -> Vec<ValidationIssue> {
        let mut findings = Vec::new();
        if self.id.is_empty()
            || self.id.contains('/')
            || self.id.contains('\\')
            || UnitKind::from_name(&self.id) != Some(self.kind)
        {
            findings.push(ValidationIssue::error(
                0,
                "unit identifier must be a valid filename matching its declared kind",
            ));
        }
        if let Some(service) = &self.service {
            if service.exec_start.is_empty() {
                findings.push(ValidationIssue::error(
                    0,
                    "service unit has no ExecStart= command",
                ));
            }
            if service.service_type == ServiceType::OneShot
                && matches!(
                    service.restart,
                    RestartPolicy::Always | RestartPolicy::OnSuccess
                )
            {
                findings.push(ValidationIssue::error(
                    0,
                    "Restart=always and Restart=on-success are invalid for Type=oneshot",
                ));
            }
            if service.service_type != ServiceType::OneShot && service.exec_start.len() > 1 {
                findings.push(ValidationIssue::error(
                    0,
                    "multiple ExecStart= commands are only accepted for Type=oneshot",
                ));
            }
            for item in &service.environment {
                let valid_key = item
                    .split_once('=')
                    .is_some_and(|(key, _)| valid_environment_key(key));
                if !valid_key {
                    findings.push(ValidationIssue::error(
                        0,
                        "Environment= entries must be valid KEY=VALUE assignments",
                    ));
                }
            }
        }
        for unsupported in &self.unsupported {
            findings.push(ValidationIssue::warning(
                unsupported.line,
                format!(
                    "unsupported directive [{}] {}= is preserved but has no runtime effect",
                    unsupported.section, unsupported.key
                ),
            ));
        }
        findings
    }
}

/// Severity of a unit validation finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationSeverity {
    /// The unit cannot be accepted by the current prototype.
    Error,
    /// The directive is retained but has no implementation.
    Warning,
}

/// One validation finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    /// Severity classification.
    pub severity: ValidationSeverity,
    /// One-based source line, or zero for a semantic finding.
    pub line: usize,
    /// Human-readable explanation.
    pub message: String,
}

impl ValidationIssue {
    fn error(line: usize, message: impl Into<String>) -> Self {
        Self {
            severity: ValidationSeverity::Error,
            line,
            message: message.into(),
        }
    }
    fn warning(line: usize, message: impl Into<String>) -> Self {
        Self {
            severity: ValidationSeverity::Warning,
            line,
            message: message.into(),
        }
    }
}

/// A line-aware unit parser error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitParseError {
    /// One-based source line, or zero for an identifier error.
    pub line: usize,
    /// Error explanation.
    pub message: String,
}

impl Display for UnitParseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(formatter, "{}", self.message)
        } else {
            write!(formatter, "line {}: {}", self.line, self.message)
        }
    }
}
impl Error for UnitParseError {}

/// Parse a unit-file string using its filename as the unit identifier.
///
/// This is deliberately a subset parser. Unknown directives are retained and
/// surfaced as validation warnings rather than silently treated as supported.
pub fn parse_unit(id: &str, input: &str) -> Result<UnitConfig, UnitParseError> {
    if id.is_empty() || id.contains('/') || id.contains('\\') {
        return Err(UnitParseError {
            line: 0,
            message: "unit identifier must be a non-empty filename".to_owned(),
        });
    }
    let kind = UnitKind::from_name(id).ok_or_else(|| UnitParseError {
        line: 0,
        message: format!("unsupported unit suffix in '{id}'"),
    })?;
    let mut unit = UnitConfig::new(id.to_owned(), kind);
    let mut section = String::new();
    for (index, raw_line) in input.lines().enumerate() {
        let line_number = index + 1;
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_owned();
            if !matches!(section.as_str(), "Unit" | "Service" | "Install") {
                return Err(UnitParseError {
                    line: line_number,
                    message: format!("unsupported section [{section}]"),
                });
            }
            if section == "Service" && kind != UnitKind::Service {
                return Err(UnitParseError {
                    line: line_number,
                    message: "[Service] is only valid in a .service unit".to_owned(),
                });
            }
            continue;
        }
        let (key, value) = line.split_once('=').ok_or_else(|| UnitParseError {
            line: line_number,
            message: "expected KEY=VALUE assignment".to_owned(),
        })?;
        let key = key.trim();
        let value = value.trim();
        if section.is_empty() {
            return Err(UnitParseError {
                line: line_number,
                message: "directive appears before a section header".to_owned(),
            });
        }
        if key.is_empty() {
            return Err(UnitParseError {
                line: line_number,
                message: "directive key must not be empty".to_owned(),
            });
        }
        apply_directive(&mut unit, &section, key, value, line_number)?;
    }
    Ok(unit)
}

/// Parse a unit file from disk and attach its source path.
pub fn parse_unit_file(path: impl AsRef<std::path::Path>) -> Result<UnitConfig, Box<dyn Error>> {
    let path = path.as_ref();
    let id = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("unit path '{}' has no UTF-8 filename", path.display()),
            )
        })?;
    let contents = std::fs::read_to_string(path)?;
    let mut unit = parse_unit(id, &contents)?;
    unit.source = Some(path.to_path_buf());
    Ok(unit)
}

fn apply_directive(
    unit: &mut UnitConfig,
    section: &str,
    key: &str,
    value: &str,
    line: usize,
) -> Result<(), UnitParseError> {
    let unsupported = || UnsupportedDirective {
        section: section.to_owned(),
        key: key.to_owned(),
        value: value.to_owned(),
        line,
    };
    match section {
        "Unit" => match key {
            "Description" => unit.description = Some(value.to_owned()),
            "Requires" => extend_words(&mut unit.requires, value),
            "Wants" => extend_words(&mut unit.wants, value),
            "BindsTo" => extend_words(&mut unit.binds_to, value),
            "PartOf" => extend_words(&mut unit.part_of, value),
            "Conflicts" => extend_words(&mut unit.conflicts, value),
            "Before" => extend_words(&mut unit.before, value),
            "After" => extend_words(&mut unit.after, value),
            "OnFailure" => extend_words(&mut unit.on_failure, value),
            _ => unit.unsupported.push(unsupported()),
        },
        "Service" => {
            let service = unit
                .service
                .as_mut()
                .expect("service section checked during parsing");
            match key {
                "Type" => {
                    service.service_type = match value {
                        "simple" => ServiceType::Simple,
                        "exec" => ServiceType::Exec,
                        "oneshot" => ServiceType::OneShot,
                        "forking" => ServiceType::Forking,
                        "dbus" => ServiceType::Dbus,
                        "notify" => ServiceType::Notify,
                        "idle" => ServiceType::Idle,
                        _ => {
                            return Err(UnitParseError {
                                line,
                                message: format!("unknown Service Type '{value}'"),
                            })
                        }
                    }
                }
                "ExecStart" => set_or_append_command(&mut service.exec_start, value),
                "ExecStop" => set_or_append_command(&mut service.exec_stop, value),
                "Restart" => {
                    service.restart = match value {
                        "no" => RestartPolicy::No,
                        "on-success" => RestartPolicy::OnSuccess,
                        "on-failure" => RestartPolicy::OnFailure,
                        "on-abnormal" => RestartPolicy::OnAbnormal,
                        "on-abort" => RestartPolicy::OnAbort,
                        "on-watchdog" => RestartPolicy::OnWatchdog,
                        "always" => RestartPolicy::Always,
                        _ => {
                            return Err(UnitParseError {
                                line,
                                message: format!("unknown Restart policy '{value}'"),
                            })
                        }
                    }
                }
                "RestartSec" => {
                    service.restart_sec = parse_duration(value).ok_or_else(|| UnitParseError {
                        line,
                        message: format!("invalid RestartSec duration '{value}'"),
                    })?
                }
                "User" => service.user = non_empty(value),
                "Group" => service.group = non_empty(value),
                "WorkingDirectory" => service.working_directory = non_empty(value).map(Into::into),
                "Environment" => {
                    if value.is_empty() {
                        service.environment.clear();
                    } else {
                        let words = crate::command::split_words(value)
                            .map_err(|message| UnitParseError { line, message })?;
                        service.environment.extend(words);
                    }
                }
                "RemainAfterExit" => {
                    service.remain_after_exit = parse_bool(value).ok_or_else(|| UnitParseError {
                        line,
                        message: format!("invalid boolean '{value}'"),
                    })?
                }
                _ => unit.unsupported.push(unsupported()),
            }
        }
        "Install" => match key {
            "WantedBy" => extend_words(&mut unit.install.wanted_by, value),
            "RequiredBy" => extend_words(&mut unit.install.required_by, value),
            "Alias" => extend_words(&mut unit.install.aliases, value),
            "Also" => extend_words(&mut unit.install.also, value),
            "DefaultInstance" => unit.install.default_instance = non_empty(value),
            _ => unit.unsupported.push(unsupported()),
        },
        _ => unreachable!("section was validated by parse_unit"),
    }
    Ok(())
}

fn extend_words(target: &mut Vec<String>, value: &str) {
    if value.is_empty() {
        target.clear();
    } else {
        target.extend(value.split_ascii_whitespace().map(str::to_owned));
    }
}
fn set_or_append_command(target: &mut Vec<String>, value: &str) {
    if value.is_empty() {
        target.clear();
    } else {
        target.push(value.to_owned());
    }
}
fn non_empty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

fn valid_environment_key(key: &str) -> bool {
    let mut characters = key.chars();
    matches!(characters.next(), Some('A'..='Z' | 'a'..='z' | '_'))
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}
fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "yes" | "true" | "1" => Some(true),
        "no" | "false" | "0" => Some(false),
        _ => None,
    }
}
fn parse_duration(value: &str) -> Option<Duration> {
    let (number, multiplier): (&str, u64) = if let Some(n) = value.strip_suffix("ms") {
        (n, 1)
    } else if let Some(n) = value.strip_suffix("us") {
        return n.parse::<u64>().ok().map(Duration::from_micros);
    } else if let Some(n) = value.strip_suffix("min") {
        (n, 60_000)
    } else if let Some(n) = value.strip_suffix('h') {
        (n, 3_600_000)
    } else if let Some(n) = value.strip_suffix('s') {
        (n, 1_000)
    } else {
        (value, 1_000)
    };
    let millis = number.parse::<u64>().ok()?.checked_mul(multiplier)?;
    Some(Duration::from_millis(millis))
}

fn strip_comment(input: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (index, character) in input.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if character == '\\' {
            escaped = true;
            continue;
        }
        if matches!(character, '\'' | '"') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
            continue;
        }
        if quote.is_none()
            && (character == '#' || character == ';')
            && (index == 0
                || input[..index]
                    .chars()
                    .last()
                    .is_some_and(char::is_whitespace))
        {
            return &input[..index];
        }
    }
    input
}

/// Return a stable map of recognized unit fields for diagnostics/tools.
pub fn unit_summary(unit: &UnitConfig) -> BTreeMap<&'static str, usize> {
    BTreeMap::from([
        ("requires", unit.requires.len()),
        ("wants", unit.wants.len()),
        ("after", unit.after.len()),
        ("before", unit.before.len()),
        ("unsupported", unit.unsupported.len()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_or_whitespace_unit_names() {
        let source = r#"[Service]
ExecStart=/bin/true
"#;
        assert!(parse_unit(".service", source).is_err());
        assert!(parse_unit("worker task.service", source).is_err());
        assert!(parse_unit(r"worker\\task.service", source).is_err());
    }

    #[test]
    fn validates_environment_variable_names() {
        let valid = parse_unit(
            "worker.service",
            r#"[Service]
ExecStart=/bin/true
Environment=WORKER_MODE=fast
"#,
        )
        .expect("valid environment parses");
        assert!(valid.validate().is_empty());

        let invalid = parse_unit(
            "worker.service",
            r#"[Service]
ExecStart=/bin/true
Environment=9WORKER=fast
"#,
        )
        .expect("environment is retained for validation");
        assert!(invalid
            .validate()
            .iter()
            .any(|issue| issue.message.contains("valid KEY=VALUE")));
    }

    #[test]
    fn strips_only_unquoted_unescaped_comments() {
        let unit = parse_unit(
            "comments.target",
            r#"[Unit]
Description=literal#hash
"#,
        )
        .expect("unit parses");
        assert_eq!(unit.description.as_deref(), Some("literal#hash"));

        let unit = parse_unit(
            "comments.target",
            r##"[Unit]
Description=quoted "# value" # trailing comment
"##,
        )
        .expect("quoted comment marker parses");
        assert_eq!(unit.description.as_deref(), Some("quoted \"# value\""));
    }

    #[test]
    fn rejects_duration_overflow() {
        assert_eq!(parse_duration("18446744073709551615h"), None);
    }

    #[test]
    fn parses_service_and_preserves_unknown_directive() {
        let source = "[Unit]\nDescription=Worker\nAfter=base.target\n\n[Service]\nType=oneshot\nExecStart=/usr/bin/true\nRestartSec=250ms\nUnknownKnob=yes\n";
        let unit = parse_unit("worker.service", source).expect("unit parses");
        assert_eq!(unit.description.as_deref(), Some("Worker"));
        assert_eq!(unit.after, vec!["base.target".to_owned()]);
        let service = unit.service.expect("service config");
        assert_eq!(service.service_type, ServiceType::OneShot);
        assert_eq!(service.restart_sec, Duration::from_millis(250));
        assert_eq!(unit.unsupported.len(), 1);
        assert_eq!(unit.unsupported[0].key, "UnknownKnob");
    }

    #[test]
    fn rejects_service_section_in_target() {
        let error = parse_unit("base.target", "[Service]\nExecStart=/bin/true\n")
            .expect_err("target must reject service section");
        assert!(error.message.contains("only valid"));
    }

    #[test]
    fn rejects_missing_exec_start_during_validation() {
        let unit = parse_unit("empty.service", "[Service]\nType=oneshot\n").expect("parse");
        assert!(unit
            .validate()
            .iter()
            .any(|issue| issue.message.contains("ExecStart")));
    }

    #[test]
    fn parses_duration_units() {
        assert_eq!(parse_duration("2min"), Some(Duration::from_secs(120)));
        assert_eq!(parse_duration("3s"), Some(Duration::from_secs(3)));
        assert_eq!(parse_duration("12ms"), Some(Duration::from_millis(12)));
        assert_eq!(parse_duration("25us"), Some(Duration::from_micros(25)));
    }

    #[test]
    fn rejects_invalid_oneshot_restart_policy() {
        let unit = parse_unit(
            "worker.service",
            "[Service]\nType=oneshot\nExecStart=/bin/true\nRestart=on-success\n",
        )
        .expect("syntax is parsed");
        assert!(unit
            .validate()
            .iter()
            .any(|issue| issue.message.contains("Restart=always")));
    }
}
