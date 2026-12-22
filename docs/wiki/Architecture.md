# Architecture

## Current architecture

```mermaid
flowchart TB
  Files["Unit files"] --> CLI["intiumctl"]
  CLI --> Core["intium-core"]
  CLI <-->|"Unix control socket"| Daemon["intiumd"]
  subgraph Modules["Current modules"]
    Unit["unit"] --> Graph["graph"]
    State["state"]
    Events["events"]
    Journal["journal"]
    Sim["simulation"]
    Protocol["protocol"]
  end
  Core --> Unit
  Core --> State
  Core --> Events
  Core --> Journal
  Core --> Sim
  Core --> Protocol
```

## Intended control plane

```mermaid
flowchart TB
  Clients["CLI / D-Bus"] --> IPC["IPC boundary"]
  IPC --> Manager["Authoritative manager"]
  Manager --> Jobs["Transaction / job engine"]
  Manager --> Registry["Unit and state registry"]
  Jobs --> Graph["Dependency planner"]
  Jobs --> Process["Process supervisor"]
  Manager --> Events["Event engine"]
  Manager --> Journal["Journal / recovery"]
  Process --> Cgroups["Resource manager"]
```

The target is a modular monolith first. Split processes only for a concrete isolation or compatibility requirement.

## Invariants
1. One owner commits lifecycle state.
2. Dependency and ordering relations stay distinct.
3. Planning is deterministic.
4. Queues and protocol/journal frames are bounded.
5. Parsing and planning have no side effects.
6. Unsupported behavior stays visible.
7. Errors and overload are observable.
8. PID 1 code remains small and auditable.

## Current module responsibilities

| Module | Role |
|---|---|
| unit | Parser, model, validator |
| graph | Reference checks, ordering edges, cycles, batches |
| state | Checked in-memory transitions |
| events | Bounded FIFO |
| journal | Project-specific append-only records |
| simulation | Side-effect-free simulation |
| protocol | Request parser; supervision lives in `intiumd` |

For B, After=A creates A → B; Before=C creates B → C. Requires and Wants do not create ordering edges. Bootstrap, transaction manager, process supervision, cgroups, D-Bus, notifications, and recovery are future work.
