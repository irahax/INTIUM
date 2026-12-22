//! Deterministic unit dependency and ordering graph.

use crate::unit::UnitConfig;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// A validated graph containing the unit set and ordering edges.
#[derive(Debug, Clone)]
pub struct UnitGraph {
    units: BTreeMap<String, UnitConfig>,
    /// Edges point from an ordering prerequisite to its successor.
    edges: BTreeMap<String, BTreeSet<String>>,
}

/// Errors reported while constructing or resolving a unit graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    /// Two input files declared the same unit identifier.
    DuplicateUnit(String),
    /// A relation points to a unit absent from the supplied set.
    MissingReference {
        /// Unit declaring the reference.
        unit: String,
        /// Directive that contains the reference.
        directive: String,
        /// Referenced unit that was not present.
        reference: String,
    },
    /// The ordering graph contains a directed cycle.
    OrderingCycle(Vec<String>),
}

impl Display for GraphError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateUnit(unit) => write!(formatter, "duplicate unit '{unit}'"),
            Self::MissingReference {
                unit,
                directive,
                reference,
            } => write!(
                formatter,
                "unit '{unit}' references missing unit '{reference}' through {directive}="
            ),
            Self::OrderingCycle(units) => {
                write!(
                    formatter,
                    "ordering cycle blocks these units: {}",
                    units.join(", ")
                )
            }
        }
    }
}
impl Error for GraphError {}

impl UnitGraph {
    /// Build a graph from an explicitly supplied closed unit set.
    ///
    /// All declared dependency and ordering references must resolve within the
    /// set. Requires= and Wants= are validated but do not create ordering edges.
    /// Only After= and Before= affect the plan.
    pub fn from_units(units: impl IntoIterator<Item = UnitConfig>) -> Result<Self, GraphError> {
        let mut indexed = BTreeMap::new();
        for unit in units {
            let id = unit.id.clone();
            if indexed.insert(id.clone(), unit).is_some() {
                return Err(GraphError::DuplicateUnit(id));
            }
        }
        let mut edges: BTreeMap<String, BTreeSet<String>> = indexed
            .keys()
            .map(|id| (id.clone(), BTreeSet::new()))
            .collect();
        for unit in indexed.values() {
            let relations: [(&str, &[String]); 8] = [
                ("Requires", &unit.requires),
                ("Wants", &unit.wants),
                ("BindsTo", &unit.binds_to),
                ("PartOf", &unit.part_of),
                ("Conflicts", &unit.conflicts),
                ("After", &unit.after),
                ("Before", &unit.before),
                ("OnFailure", &unit.on_failure),
            ];
            for (directive, references) in relations {
                for reference in references {
                    if !indexed.contains_key(reference) {
                        return Err(GraphError::MissingReference {
                            unit: unit.id.clone(),
                            directive: directive.to_owned(),
                            reference: reference.clone(),
                        });
                    }
                }
            }
            for prerequisite in &unit.after {
                edges
                    .get_mut(prerequisite)
                    .expect("all graph nodes were indexed")
                    .insert(unit.id.clone());
            }
            for successor in &unit.before {
                edges
                    .get_mut(&unit.id)
                    .expect("all graph nodes were indexed")
                    .insert(successor.clone());
            }
        }
        Ok(Self {
            units: indexed,
            edges,
        })
    }

    /// Return the graph's units, sorted by identifier.
    pub fn units(&self) -> &BTreeMap<String, UnitConfig> {
        &self.units
    }

    /// Resolve deterministic concurrently eligible batches. This is a plan,
    /// not an executor; every batch is lexicographically sorted.
    pub fn topological_batches(&self) -> Result<Vec<Vec<String>>, GraphError> {
        let mut indegree: BTreeMap<String, usize> =
            self.units.keys().map(|id| (id.clone(), 0)).collect();
        for successors in self.edges.values() {
            for successor in successors {
                *indegree
                    .get_mut(successor)
                    .expect("successor is a graph node") += 1;
            }
        }
        let mut batches = Vec::new();
        while !indegree.is_empty() {
            let ready: Vec<String> = indegree
                .iter()
                .filter(|(_, degree)| **degree == 0)
                .map(|(id, _)| id.clone())
                .collect();
            if ready.is_empty() {
                return Err(GraphError::OrderingCycle(
                    indegree.keys().cloned().collect(),
                ));
            }
            for unit in &ready {
                indegree.remove(unit);
            }
            for unit in &ready {
                if let Some(successors) = self.edges.get(unit) {
                    for successor in successors {
                        if let Some(degree) = indegree.get_mut(successor) {
                            *degree -= 1;
                        }
                    }
                }
            }
            batches.push(ready);
        }
        Ok(batches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unit::parse_unit;
    fn parse(id: &str, source: &str) -> UnitConfig {
        parse_unit(id, source).expect("test unit parses")
    }

    #[test]
    fn after_creates_ordering_edge() {
        let base = parse("base.target", "[Unit]\nDescription=Base\n");
        let app = parse(
            "app.service",
            "[Unit]\nAfter=base.target\n[Service]\nExecStart=/bin/true\n",
        );
        let graph = UnitGraph::from_units([app, base]).expect("graph builds");
        assert_eq!(
            graph.topological_batches().expect("plan resolves"),
            vec![
                vec!["base.target".to_owned()],
                vec!["app.service".to_owned()]
            ]
        );
    }

    #[test]
    fn requires_does_not_imply_ordering() {
        let base = parse("base.target", "[Unit]\nDescription=Base\n");
        let app = parse(
            "app.service",
            "[Unit]\nRequires=base.target\n[Service]\nExecStart=/bin/true\n",
        );
        let graph = UnitGraph::from_units([app, base]).expect("graph builds");
        assert_eq!(
            graph.topological_batches().expect("plan resolves")[0].len(),
            2
        );
    }

    #[test]
    fn detects_ordering_cycles() {
        let first = parse("first.target", "[Unit]\nAfter=second.target\n");
        let second = parse("second.target", "[Unit]\nAfter=first.target\n");
        let graph = UnitGraph::from_units([first, second]).expect("graph builds");
        assert!(matches!(
            graph.topological_batches(),
            Err(GraphError::OrderingCycle(_))
        ));
    }

    #[test]
    fn rejects_missing_references() {
        let unit = parse("app.target", "[Unit]\nWants=missing.target\n");
        assert!(matches!(
            UnitGraph::from_units([unit]),
            Err(GraphError::MissingReference { .. })
        ));
    }
}
