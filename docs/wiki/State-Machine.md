# State Machine

The current state module defines unit lifecycle states and validates allowed transitions. It is an in-memory primitive, not a running service manager.

## Required properties

A future manager must be the sole writer of committed unit and job state. Transitions should be explicit, validated, observable, deterministic under a given event sequence, and recoverable where required.

## Not currently provided

No process inspection, readiness detection, restart policy enforcement, job/transaction ownership, canonical persistent snapshot, or crash recovery exists.

## Debugging a rejected transition

1. Record unit ID, source state, and requested destination.
2. Inspect `crates/intium-core/src/state.rs`.
3. Add a regression test for valid and invalid edges.
4. Do not broaden transitions just to satisfy a test; document lifecycle rationale.

Future design should keep unit, job, process-instance, readiness, and manager/boot phase states conceptually distinct.
