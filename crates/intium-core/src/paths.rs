//! Default per-user locations, following the XDG base directory convention.

use std::env;
use std::path::PathBuf;

fn base(variable: &str, fallback: &str) -> Result<PathBuf, String> {
    let absolute = |name: &str| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    absolute(variable)
        .or_else(|| absolute("HOME").map(|home| home.join(fallback)))
        .ok_or_else(|| format!("neither {variable} nor HOME is set to an absolute path"))
}

/// Directory holding the user's unit files.
pub fn unit_dir() -> Result<PathBuf, String> {
    Ok(base("XDG_CONFIG_HOME", ".config")?.join("intium"))
}

/// Directory holding logs and the enabled list.
pub fn state_dir() -> Result<PathBuf, String> {
    Ok(base("XDG_STATE_HOME", ".local/state")?.join("intium"))
}

/// Control socket path.
pub fn socket() -> Result<PathBuf, String> {
    match env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) {
        Some(path) if path.is_absolute() => Ok(path.join("intium.sock")),
        _ => Ok(state_dir()?.join("intium.sock")),
    }
}
