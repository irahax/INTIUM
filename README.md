<div align="center">
  <img src="assets/1797937153157.png" width="176" alt="INTIUM logo">

  <h1>INTIUM</h1>
  <p><strong>Independent Initialization and Runtime Management System</strong></p>
  <p><em>One control plane. A predictable start.</em></p>

  <p>
    <a href="https://github.com/irahax/INTIUM/actions/workflows/ci.yml?query=branch%3Adevelopment%2Ffoundation">
      <img src="https://github.com/irahax/INTIUM/actions/workflows/ci.yml/badge.svg?branch=development%2Ffoundation" alt="CI">
    </a>
    <img src="https://img.shields.io/badge/platform-Linux-444444" alt="Platform: Linux">
    <img src="https://img.shields.io/badge/language-Rust-B7410E" alt="Language: Rust">
    <img src="https://img.shields.io/badge/license-MIT-555555" alt="License: MIT">
  </p>

  <p>
    <a href="ARCHITECTURE.md">Architecture</a> ·
    <a href="SYSTEMD_COMPATIBILITY.md">Compatibility</a> ·
    <a href="ROADMAP.md">Roadmap</a> ·
    <a href="THREAT_MODEL.md">Security</a> ·
    <a href="CONTRIBUTING.md">Contributing</a>
  </p>
</div>

---

> **Development status — early foundation (0.1.0).** INTIUM is not a production init system, does not replace systemd, and is not ready to run as PID 1. The current daemon is an explicitly launched, unprivileged, read-only development endpoint. Do not install it as `/sbin/init`.

## What it is

INTIUM is an independent Linux initialization and service-management project written in Rust. It is being built around a simple architectural rule: **one authoritative manager owns lifecycle decisions**.

Systemd ecosystem compatibility is a core design constraint, not a marketing checkbox. Unit syntax, dependency semantics, service behavior, IPC, resource management, and userspace integration must each earn their compatibility status through implementation and tests. An accepted directive is not automatically an implemented feature.

The project favors a small critical control plane, explicit state transitions, deterministic planning, bounded event delivery, and carefully documented boundaries.

## The foundation

The current repository contains a working development foundation:

- **Unit model and parser** — a conservative subset of `[Unit]`, `[Service]`, and `[Install]`.
- **Visible limitations** — unknown directives are retained and reported instead of being silently treated as supported.
- **Dependency graph** — reference validation, ordering edges, directed-cycle detection, and deterministic topological batches.
- **Correct ordering distinction** — `Requires=` and `Wants=` do not create ordering; `After=` and `Before=` do.
- **Lifecycle state store** — checked transitions between explicit unit states.
- **Bounded event queue** — FIFO delivery with an explicit overflow result.
- **Development journal** — versioned, append-only records in the INTIUM-specific `INTIUMJ1` format.
- **Simulation engine** — deterministic planning simulation without starting processes or changing host state.
- **Development tools** — `intiumctl` for validation/planning and `intiumd` for a small read-only Unix socket protocol.

The foundation currently has **18 focused regression tests**. The latest completed code validation ran formatting, tests, Clippy, and the workspace build successfully; see [GitHub Actions](https://github.com/irahax/INTIUM/actions).

## How the pieces fit

The current implementation is intentionally smaller than the target architecture:

```text
                         INTIUM — current foundation

  unit files ────────> intiumctl ────────> intium-core
                                             │
                 ┌───────────────────────────┤
                 │                           │
           Unit parser                 Dependency graph
           + validator                 + deterministic plan
                 │                           │
                 ├──────────────┬────────────┤
                                │
                       State / Events
                                │
                       Journal / Simulator

  intiumctl  <──── Unix-domain socket ────>  intiumd
                 read-only dev protocol
```

The longer-term design keeps lifecycle ownership centralized while separating meaningful subsystem boundaries: bootstrap, unit loading, transactions, process supervision, resources, IPC, compatibility, journaling, and recovery. Those future boundaries are described in [ARCHITECTURE.md](ARCHITECTURE.md); they are not claims that those subsystems already exist.

## Try the prototype

### Requirements

- Linux
- Stable Rust toolchain
- Cargo
- Rust 1.75 or newer

### Build and verify

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --workspace
```

### Validate and plan example units

```sh
cargo run -p intiumctl -- validate examples/base.target examples/worker.service
cargo run -p intiumctl -- plan examples/base.target examples/worker.service
```

The planner prints deterministic batches. Units in the same batch have no ordering edge between them in the current graph.

### Run the read-only development daemon

In one terminal:

```sh
cargo run -p intiumd -- --socket /tmp/intium-dev.sock
```

In another:

```sh
cargo run -p intiumctl -- ping /tmp/intium-dev.sock
```

The daemon exposes only `PING`, `VERSION`, and a development-only `STATUS` response. It has no start, stop, restart, reload, or process-supervision commands. Its protocol is not the systemd D-Bus API.

## systemd compatibility

Compatibility is tracked conservatively. This is a snapshot of the 0.1.0 foundation, not a promise of full systemd behavior.

| Area | Status | What that means today |
|---|---|---|
| Unit-file sections and selected directives | Partial | Basic parser subset; no full grammar or drop-in merging |
| `Requires=` / `Wants=` | Partial | Parsed and reference-checked; no activation propagation |
| `After=` / `Before=` | Partial | Deterministic ordering graph and cycle detection |
| Service types and command directives | Partial | Syntax/model only; commands are never executed |
| Targets | Partial | Recognized and included in planning |
| Unknown directives | Implemented | Preserved and surfaced as warnings |
| D-Bus, `sd_notify`, `libsystemd` ABI | Planned | No compatible interface yet |
| cgroups v2, watchdogs, sandboxing | Planned | No resource enforcement or service isolation yet |
| PID 1 and boot integration | Not implemented | No boot integration; not safe to use as system init |

The complete directive-by-directive matrix and compatibility policy live in [SYSTEMD_COMPATIBILITY.md](SYSTEMD_COMPATIBILITY.md).

## Where the project is going

| Milestone | Focus |
|---|---|
| **M0 — Foundation** | Workspace, parser subset, graph planner, state/events, journal, simulator, CLI, CI |
| **M1 — Unit correctness** | More complete grammar, drop-ins, specifiers, differential fixtures |
| **M2 — Transactions** | Job lifecycle, ordering, cancellation, timeouts, recovery |
| **M3 — Process supervision** | Safe spawning, reaping, signals, service types, restart behavior |
| **M4 — Linux resources** | cgroups v2, accounting, activation, watchdogs |
| **M5 — Compatibility** | D-Bus, `sd_notify`, ABI, CLI and userspace integrations |
| **M6 — Boot research** | PID 1 behavior and QEMU-only boot validation |

Each milestone is gated by implementation, tests, and an updated compatibility record. See [ROADMAP.md](ROADMAP.md) for the full checklist.

## Repository map

| Path | Purpose |
|---|---|
| `crates/intium-core/` | Shared models and development engine primitives |
| `binaries/intiumctl/` | Validation and planning CLI |
| `binaries/intiumd/` | Read-only development daemon |
| `protocols/` | Development IPC protocol notes |
| `schemas/` | Parser scope and schema documentation |
| `examples/` | Small example unit files |
| `tests/fixtures/` | Parser and graph fixtures |
| `.github/workflows/` | GitHub Actions checks |

## Engineering principles

1. **One lifecycle authority.** Subsystems may report facts or propose work; they do not become competing managers.
2. **Semantics before surface compatibility.** Matching names is not enough; behavior must match and be tested.
3. **Deterministic by default.** Planning and state changes should be understandable and reproducible.
4. **Bounded resources.** Queues, protocol messages, and journal records have explicit limits.
5. **No silent compatibility.** Unknown or incomplete behavior stays visible.
6. **No risky host experiments.** Development does not replace the host init, modify a bootloader, or alter system services.

## Safety and scope

The current tools are for development and simulation. Unit command strings are parsed and retained, never executed. The daemon is unprivileged and read-only. There are no installation scripts or bootloader changes.

PID 1 experiments, privileged process management, cgroups, mounts, and shutdown behavior require separate review and isolated testing in a disposable virtual machine with a documented recovery path. Read [THREAT_MODEL.md](THREAT_MODEL.md) and [docs/development-boundaries.md](docs/development-boundaries.md) before working in those areas.

## Contributing

INTIUM is early-stage systems software. Contributions should include focused tests, state their compatibility impact, and document anything that cannot be tested locally. Start with [CONTRIBUTING.md](CONTRIBUTING.md).

## License

INTIUM is distributed under the MIT License. See [LICENSE](LICENSE).
