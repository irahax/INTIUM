//! Deterministic unit dependency and ordering graph.

use crate::unit::{UnitConfig, ValidationSeverity};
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
    /// A unit contains one or more validation errors.
    InvalidUnit {
        /// Unit that failed validation.
        unit: String,
        /// Validation error messages.
        issues: Vec<String>,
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
            Self::InvalidUnit { unit, issues } => write!(
                formatter,
                "unit '{unit}' failed validation: {}",
                issues.join("; ")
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
            let issues: Vec<String> = unit
                .validate()
                .into_iter()
                .filter(|issue| issue.severity == ValidationSeverity::Error)
                .map(|issue| issue.message)
                .collect();
            if !issues.is_empty() {
                return Err(GraphError::InvalidUnit { unit: id, issues });
            }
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
        let mut ready: BTreeSet<String> = indegree
            .iter()
            .filter(|(_, degree)| **degree == 0)
            .map(|(id, _)| id.clone())
            .collect();
        let mut batches = Vec::new();

        while !ready.is_empty() {
            let batch: Vec<String> = std::mem::take(&mut ready).into_iter().collect();
            for unit in &batch {
                indegree.remove(unit);
            }
            for unit in &batch {
                if let Some(successors) = self.edges.get(unit) {
                    for successor in successors {
                        if let Some(degree) = indegree.get_mut(successor) {
                            *degree -= 1;
                            if *degree == 0 {
                                ready.insert(successor.clone());
                            }
                        }
                    }
                }
            }
            batches.push(batch);
        }

        if !indegree.is_empty() {
            return Err(GraphError::OrderingCycle(
                indegree.keys().cloned().collect(),
            ));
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
    fn before_creates_ordering_edge() {
        let first = parse("first.target", "[Unit]\nBefore=second.target\n");
        let second = parse("second.target", "[Unit]\n");
        let graph = UnitGraph::from_units([second, first]).expect("graph builds");
        assert_eq!(
            graph.topological_batches().expect("plan resolves"),
            vec![
                vec!["first.target".to_owned()],
                vec!["second.target".to_owned()]
            ]
        );
    }

    #[test]
    fn rejects_invalid_units_before_planning() {
        let invalid = parse("broken.service", "[Service]\nType=simple\n");
        assert!(matches!(
            UnitGraph::from_units([invalid]),
            Err(GraphError::InvalidUnit { .. })
        ));
    }

    #[test]
    fn rejects_duplicate_unit_identifiers() {
        let first = parse("same.target", "[Unit]\nDescription=first\n");
        let second = parse("same.target", "[Unit]\nDescription=second\n");
        assert_eq!(
            UnitGraph::from_units([first, second]).expect_err("duplicate is rejected"),
            GraphError::DuplicateUnit("same.target".to_owned())
        );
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
    fn independent_units_share_a_sorted_deterministic_batch() {
        let zulu = parse("zulu.target", "[Unit]\\nDescription=Zulu\\n");
        let alpha = parse("alpha.target", "[Unit]\\nDescription=Alpha\\n");
        let middle = parse("middle.target", "[Unit]\\nDescription=Middle\\n");

        let first = UnitGraph::from_units([zulu.clone(), alpha.clone(), middle.clone()])
            .expect("graph builds");
        let second = UnitGraph::from_units([middle, zulu, alpha]).expect("graph builds");

        let expected = vec![vec![
            "alpha.target".to_owned(),
            "middle.target".to_owned(),
            "zulu.target".to_owned(),
        ]];
        assert_eq!(
            first.topological_batches().expect("plan resolves"),
            expected
        );
        assert_eq!(
            second.topological_batches().expect("plan resolves"),
            expected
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
