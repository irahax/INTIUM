//! Minimal line-oriented local control protocol for the development daemon.

use crate::VERSION;

/// Handle one untrusted request without performing privileged operations.
pub fn handle_request(request: &str) -> String {
    let request = request.strip_suffix('\n').unwrap_or(request);
    let request = request.strip_suffix('\r').unwrap_or(request);
    match request {
        "PING" => "PONG\n".to_owned(),
        "VERSION" => format!("INTIUM/{VERSION}\n"),
        "STATUS" => "state=development-only\npid1=false\nprocess_supervision=false\n".to_owned(),
        _ => "ERR unknown_command\n".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_whitespace_and_multiple_commands() {
        assert!(handle_request(" PING\\n").starts_with("ERR"));
        assert!(handle_request("PING\\nVERSION").starts_with("ERR"));
        assert!(handle_request("PING\\n\\n").starts_with("ERR"));
    }

    #[test]
    fn protocol_is_explicitly_read_only() {
        assert_eq!(handle_request("PING\n"), "PONG\n");
        assert!(handle_request("STATUS").contains("process_supervision=false"));
        assert!(handle_request("START demo.service").starts_with("ERR"));
    }
}
