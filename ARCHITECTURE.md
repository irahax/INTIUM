# INTIUM architecture

## Current boundary

The current code is an unprivileged foundation, not a functioning system init. intiumd is an explicitly launched development process. Parsing, graph resolution, state, event delivery, journaling, and simulation are library modules in intium-core. No component owns PID 1, creates cgroups, changes credentials, or supervises host processes.

```text
intiumctl ───────┐
                 ├── Unix-domain socket ── intiumd (read-only protocol)
unit files ──────┘

intium-core
  ├── unit parser and validator
  ├── dependency / ordering graph
  ├── deterministic planner
  ├── lifecycle state store
  ├── bounded event queue
  ├── append-only development journal
  └── side-effect-free simulator
```

## Intended control plane

A future runtime will retain one authoritative manager for unit and job lifecycle decisions. Parsing, dependency analysis, scheduling, process supervision, resource management, IPC, and compatibility adapters may have separate module boundaries, but they must not independently own lifecycle state.

The control plane should use event-driven state changes, bounded queues with explicit overflow behavior, and deterministic planning. Independent jobs may run concurrently only after dependency and ordering constraints are resolved. A scheduler must not infer ordering from Requires= or Wants=.

## Ordering semantics

For a unit B:
- B After=A creates an ordering edge A -> B.
- B Before=C creates an ordering edge B -> C.
- Requires=A establishes a requirement relation but does not create an ordering edge.
- Wants=A establishes a weak requirement relation but does not create an ordering edge.

The current graph resolver requires references to be present in the supplied closed unit set. Production loading will need explicit rules for missing, generated, transient, and externally supplied units.

## Crates

- intium-core: shared model and contained engine primitives.
- intiumctl: development CLI.
- intiumd: explicitly launched, unprivileged IPC prototype.

Separate crates will be added only when their interfaces and ownership are meaningful.

## Subsystem status

| Subsystem | Current status |
|---|---|
| Bootstrap / PID 1 | Not implemented |
| Init Core | Not implemented |
| Unit Engine | Partial parser and validator |
| Dependency Graph | Reference validation, ordering edges, cycle detection |
| Job Scheduler | Deterministic planner only; no execution |
| Event Engine | Bounded FIFO primitive; no reactor |
| State Engine | Checked in-memory lifecycle transitions |
| Recovery Engine | Not implemented |
| Process Manager | Not implemented |
| Resource Manager | Not implemented |
| IPC | Read-only Unix socket; no D-Bus |
| Compatibility | Parser foundation only |
| Journal | Project-specific append-only format |
| Configuration | Not implemented |

## Trust and performance

Unit files and local IPC are untrusted input. The parser returns line-aware errors, preserves unsupported syntax, and avoids shell evaluation. The simulator has no external side effects. Future process execution must validate executable paths, environment, identities, namespaces, capabilities, and resource constraints.

The runtime architecture should avoid busy polling, use bounded queues and requests, keep plan ordering deterministic, and add dependencies only when a concrete capability requires them.
