//! Minimal line-oriented local control protocol.

/// One validated request from a client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Liveness check.
    Ping,
    /// Daemon version.
    Version,
    /// Every loaded unit with its state.
    List,
    /// Manager summary, or details for one unit.
    Status(Option<String>),
    /// Start a unit and its dependencies.
    Start(String),
    /// Stop a unit and the units that require it.
    Stop(String),
    /// Stop, then start.
    Restart(String),
    /// Start this unit whenever the daemon starts.
    Enable(String),
    /// Undo `Enable`.
    Disable(String),
    /// Recent output of a unit.
    Logs(String),
    /// Re-read unit files.
    Reload,
    /// Stop every unit and exit.
    Shutdown,
}

/// Parse exactly one request line. Surplus whitespace or lines are rejected.
pub fn parse_request(request: &str) -> Option<Request> {
    let request = request.strip_suffix('\n').unwrap_or(request);
    let request = request.strip_suffix('\r').unwrap_or(request);
    let mut parts = request.split(' ');
    let verb = parts.next()?;
    let unit = parts.next();
    if parts.next().is_some() {
        return None;
    }
    if let Some(name) = unit {
        crate::unit::UnitKind::from_name(name)?;
    }
    let name = unit.map(str::to_owned);
    Some(match (verb, name) {
        ("PING", None) => Request::Ping,
        ("VERSION", None) => Request::Version,
        ("LIST", None) => Request::List,
        ("RELOAD", None) => Request::Reload,
        ("SHUTDOWN", None) => Request::Shutdown,
        ("STATUS", unit) => Request::Status(unit),
        ("START", Some(unit)) => Request::Start(unit),
        ("STOP", Some(unit)) => Request::Stop(unit),
        ("RESTART", Some(unit)) => Request::Restart(unit),
        ("ENABLE", Some(unit)) => Request::Enable(unit),
        ("DISABLE", Some(unit)) => Request::Disable(unit),
        ("LOGS", Some(unit)) => Request::Logs(unit),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_whitespace_and_multiple_commands() {
        for bad in [" PING\n", "PING\nVERSION", "PING\n\n", "START  a.service"] {
            assert_eq!(parse_request(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn rejects_path_like_unit_names() {
        assert_eq!(parse_request("LOGS ../x.service"), None);
        assert_eq!(parse_request("START demo"), None);
        assert_eq!(
            parse_request("START demo.service\n"),
            Some(Request::Start("demo.service".to_owned()))
        );
    }
}
