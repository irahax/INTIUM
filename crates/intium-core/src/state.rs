//! Explicit unit lifecycle state transitions.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Simplified lifecycle states used by the development engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UnitState {
    /// No active process or job is known.
    Inactive,
    /// Startup is in progress.
    Activating,
    /// Unit has reached its active condition.
    Active,
    /// Shutdown is in progress.
    Deactivating,
    /// A job or process failed.
    Failed,
    /// Reload is in progress.
    Reloading,
}

/// An attempted lifecycle transition that is not allowed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidTransition {
    /// Unit being changed.
    pub unit: String,
    /// Current state.
    pub from: UnitState,
    /// Requested state.
    pub to: UnitState,
}

impl Display for InvalidTransition {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid state transition for '{}': {:?} -> {:?}",
            self.unit, self.from, self.to
        )
    }
}

impl Error for InvalidTransition {}

/// In-memory authoritative state table for the prototype engine.
#[derive(Debug, Default, Clone)]
pub struct StateStore {
    states: BTreeMap<String, UnitState>,
}

impl StateStore {
    /// Create an empty state table; unknown units are considered inactive.
    pub fn new() -> Self {
        Self::default()
    }

    /// Read a unit's current state.
    pub fn get(&self, unit: &str) -> UnitState {
        self.states
            .get(unit)
            .copied()
            .unwrap_or(UnitState::Inactive)
    }

    /// Apply a checked state transition.
    pub fn transition(
        &mut self,
        unit: &str,
        to: UnitState,
    ) -> Result<UnitState, InvalidTransition> {
        let from = self.get(unit);
        if !allowed(from, to) {
            return Err(InvalidTransition {
                unit: unit.to_owned(),
                from,
                to,
            });
        }
        self.states.insert(unit.to_owned(), to);
        Ok(to)
    }

    /// Return a stable snapshot of all explicitly stored states.
    pub fn snapshot(&self) -> &BTreeMap<String, UnitState> {
        &self.states
    }
}

fn allowed(from: UnitState, to: UnitState) -> bool {
    use UnitState::{Activating, Active, Deactivating, Failed, Inactive, Reloading};
    matches!(
        (from, to),
        (Inactive, Activating)
            | (Activating, Active)
            | (Activating, Failed)
            | (Active, Deactivating)
            | (Active, Reloading)
            | (Reloading, Active)
            | (Reloading, Failed)
            | (Deactivating, Inactive)
            | (Deactivating, Failed)
            | (Failed, Activating)
            | (Failed, Inactive)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_lifecycle_transitions() {
        let mut states = StateStore::new();
        states
            .transition("demo.service", UnitState::Activating)
            .expect("start");
        states
            .transition("demo.service", UnitState::Active)
            .expect("ready");
        states
            .transition("demo.service", UnitState::Deactivating)
            .expect("stop");
        states
            .transition("demo.service", UnitState::Inactive)
            .expect("stopped");
        assert_eq!(states.get("demo.service"), UnitState::Inactive);
    }

    #[test]
    fn rejects_skipping_deactivation() {
        let mut states = StateStore::new();
        states
            .transition("demo.service", UnitState::Activating)
            .expect("start");
        states
            .transition("demo.service", UnitState::Active)
            .expect("ready");
        assert!(states
            .transition("demo.service", UnitState::Inactive)
            .is_err());
    }
}
