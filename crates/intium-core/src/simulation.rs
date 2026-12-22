//! Deterministic, side-effect-free execution simulation.

use crate::state::UnitState;
use std::collections::BTreeSet;

/// One simulated transition in a unit activation transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationEvent {
    /// Unit identifier.
    pub unit: String,
    /// State reached by the simulated unit.
    pub state: UnitState,
}

/// Result of a simulation, including events emitted before an injected failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationResult {
    /// Ordered transition log.
    pub events: Vec<SimulationEvent>,
    /// First unit configured to fail, if any.
    pub failed_unit: Option<String>,
}

/// Runs plans without spawning processes or changing host state.
pub struct SimulationEngine;

impl SimulationEngine {
    /// Simulate a batch plan. Injected failures stop later batches.
    pub fn run(plan: &[Vec<String>], failing_units: &BTreeSet<String>) -> SimulationResult {
        let mut result = SimulationResult {
            events: Vec::new(),
            failed_unit: None,
        };
        for batch in plan {
            for unit in batch {
                result.events.push(SimulationEvent {
                    unit: unit.clone(),
                    state: UnitState::Activating,
                });
                if failing_units.contains(unit) {
                    result.events.push(SimulationEvent {
                        unit: unit.clone(),
                        state: UnitState::Failed,
                    });
                    result.failed_unit = Some(unit.clone());
                    return result;
                }
                result.events.push(SimulationEvent {
                    unit: unit.clone(),
                    state: UnitState::Active,
                });
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulates_success_without_side_effects() {
        let plan = vec![vec!["a.target".to_owned()], vec!["b.service".to_owned()]];
        let result = SimulationEngine::run(&plan, &BTreeSet::new());
        assert_eq!(result.failed_unit, None);
        assert_eq!(result.events.len(), 4);
        assert_eq!(result.events[3].state, UnitState::Active);
    }

    #[test]
    fn failure_stops_later_batches() {
        let plan = vec![vec!["a.service".to_owned()], vec!["b.service".to_owned()]];
        let failures = BTreeSet::from(["a.service".to_owned()]);
        let result = SimulationEngine::run(&plan, &failures);
        assert_eq!(result.failed_unit.as_deref(), Some("a.service"));
        assert_eq!(result.events.len(), 2);
    }

    #[test]
    fn failure_stops_remaining_units_in_the_same_batch() {
        let plan = vec![
            vec![
                "a.service".to_owned(),
                "b.service".to_owned(),
                "c.service".to_owned(),
            ],
            vec!["later.target".to_owned()],
        ];
        let failures = BTreeSet::from(["b.service".to_owned()]);

        let result = SimulationEngine::run(&plan, &failures);

        assert_eq!(result.failed_unit.as_deref(), Some("b.service"));
        assert_eq!(
            result.events,
            vec![
                SimulationEvent {
                    unit: "a.service".to_owned(),
                    state: UnitState::Activating,
                },
                SimulationEvent {
                    unit: "a.service".to_owned(),
                    state: UnitState::Active,
                },
                SimulationEvent {
                    unit: "b.service".to_owned(),
                    state: UnitState::Activating,
                },
                SimulationEvent {
                    unit: "b.service".to_owned(),
                    state: UnitState::Failed,
                },
            ]
        );
    }
}
