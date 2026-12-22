# Current Status

This page describes the 0.1.0 development foundation, not the roadmap.

## Runtime boundary

INTIUM currently consists of a Rust library, a CLI, and an explicitly launched daemon. It does not own PID 1, spawn or supervise services, mount filesystems, manage cgroups, or shut down the host.

## Implemented foundation

| Capability | Status | Boundary |
|---|---|---|
| Unit parsing | Partial | Basic line-oriented subset; rejects empty/whitespace names and validates environment keys |
| Validation | Partial | Selected checks and diagnostics |
| Unknown directives | Implemented | Preserved with source information |
| Unit kind inference | Partial | Selected suffixes |
| Dependency references | Partial | Checked against supplied closed set |
| Ordering graph | Implemented | Validates unit inputs; After/Before edges; deterministic ordered frontier |
| Cycle detection | Implemented | Cycles prevent planning |
| Deterministic batches | Implemented | Stable topological output |
| Lifecycle state | Partial | In-memory checked transitions |
| Event queue | Partial | Bounded FIFO primitive |
| Journal | Partial | INTIUM-specific append-only format; contiguous sequence checks and append rollback; no rotation/replay |
| Simulation | Implemented | No external side effects |
| CLI | Partial | Aggregated validate/plan diagnostics; bounded ping response and timeout |
| IPC daemon | Partial | Supervises user services; one-command protocol; 256-byte request limit, timeouts, 0600 socket, identity-aware cleanup |

## Not implemented

PID 1, process supervision, transactions, D-Bus, sd_notify, libsystemd ABI, cgroups v2, activation, mount/swap management, sandboxing, generators, tmpfiles, sysusers, journal compatibility, install/enable/disable.

## CLI truth table

| Command | Effect |
|---|---|
| validate | Parse and validate files |
| plan | Build graph and print batches |
| ping | Send PING to daemon |
| version | Print version |
| help | Print usage |

No start, stop, restart, enable, disable, daemon-reload, or unit status command exists.

Update this page whenever a subsystem's behavior boundary changes.
