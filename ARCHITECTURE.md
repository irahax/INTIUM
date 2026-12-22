# INTIUM Architecture

<div align="center">
  <img src="assets/intium-banner.svg" width="100%" alt="INTIUM architecture banner" />
</div>

> This document separates current code from target design. A diagram or named subsystem is not proof that it has been implemented.

## Current implementation

```mermaid
flowchart TB
  Files["Unit files"] --> CLI["intiumctl"]
  CLI --> Core["intium-core"]
  CLI <-->|"read-only Unix socket"| Daemon["intiumd"]
  subgraph Modules["Current core modules"]
    Unit["unit parser / validator"]
    Graph["dependency graph / planner"]
    State["state transitions"]
    Events["bounded FIFO"]
    Journal["append-only journal"]
    Sim["simulation"]
    Protocol["read-only protocol"]
  end
  Core --> Unit
  Core --> Graph
  Core --> State
  Core --> Events
  Core --> Journal
  Core --> Sim
  Core --> Protocol
```

The current code is an unprivileged development foundation. It does not own PID 1, spawn or supervise host processes, create cgroups, change credentials, mount filesystems, or perform shutdown.

## Intended control plane

```mermaid
flowchart TB
  Clients["CLI / D-Bus clients"] --> IPC["IPC and compatibility boundary"]
  IPC --> Manager["Authoritative lifecycle manager"]
  Manager --> Tx["Transaction and job engine"]
  Manager --> Registry["Unit and state registry"]
  Tx --> Planner["Dependency and ordering planner"]
  Tx --> Supervisor["Process supervisor"]
  Manager --> Event["Bounded event engine"]
  Manager --> Journal["Journal and recovery"]
  Supervisor --> Resource["cgroups / resource manager"]
  Registry --> Loader["Unit and configuration loader"]
```

The target design is a modular monolith initially. Separate processes should be introduced only when a concrete isolation or compatibility requirement justifies the extra IPC and failure boundaries.

## Invariants

1. One authoritative owner commits lifecycle state.
2. Dependency relations and ordering relations are distinct.
3. Planning is deterministic.
4. Queues, protocol frames, and journal records are bounded.
5. Parsing and planning have no external side effects.
6. Unsupported directives remain visible.
7. Errors and overload are observable.
8. PID 1 code, if implemented, remains small and auditable.

## Current module ownership

| Module | Responsibility |
|---|---|
| `unit` | Unit model, conservative parser, validation |
| `graph` | Reference checks, ordering edges, cycle detection, topological batches |
| `state` | Checked in-memory state transitions |
| `events` | Bounded FIFO event queue |
| `journal` | Project-specific append-only record format |
| `simulation` | Side-effect-free plan simulation |
| `protocol` | Development daemon request handling |

## Ordering semantics

For unit B:
- `B After=A` creates edge A → B.
- `B Before=C` creates edge B → C.
- `B Requires=A` establishes a requirement relation, not an ordering edge.
- `B Wants=A` establishes a weak requirement relation, not an ordering edge.

## Future subsystem boundaries

Bootstrap/PID 1, transaction manager, process supervision, cgroups/resource management, D-Bus compatibility, service notifications, recovery, and production configuration are future work. Each needs an explicit owner, failure model, resource bounds, and test strategy.

See the [Architecture Wiki](docs/wiki/Architecture.md) for subsystem-level detail.
