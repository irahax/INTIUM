//! Shared, unprivileged foundations for the INTIUM Linux init project.
//!
//! This crate intentionally does not implement PID 1 or launch/terminate host
//! processes (supervision lives in `intiumd`). It provides parsers, deterministic planning, state primitives,
//! bounded event delivery, a small append-only journal, and a simulation layer.

pub mod command;
pub mod events;
pub mod graph;
pub mod journal;
pub mod paths;
pub mod protocol;
pub mod simulation;
pub mod state;
pub mod unit;

/// Version of the INTIUM development protocol and workspace.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
