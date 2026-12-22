# Dependencies and Ordering

A dependency answers which units are pulled into or affect a transaction. Ordering answers which unit is processed first. These are different relations.

| Directive on B | Current graph meaning |
|---|---|
| After=A | Ordering edge A → B |
| Before=C | Ordering edge B → C |
| Requires=A | Requirement relation; no ordering edge |
| Wants=A | Weak requirement relation; no ordering edge |

## Topological batches

The planner returns deterministic topological batches. Units in one batch have no ordering edge requiring one to precede another in the current graph. This is a plan only; no jobs are executed.

## Cycles

An ordering cycle prevents a valid plan. Convert Before/After directives to directed edges, follow arrows until they return to a visited unit, then correct the conflicting relation.

Do not turn Requires or Wants into ordering edges to hide a cycle.

## Missing references

The current graph expects referenced units in the supplied closed set. Production loading must define behavior for missing, generated, transient, aliased, and externally provided units.

## Future transaction semantics

Pull-in behavior, failure propagation, start/stop ordering, conflicts, job replacement, cancellation, timeouts, conditions, and assertions require a dedicated transaction design.
