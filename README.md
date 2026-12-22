<div align="center">

  <img src="assets/1797937153157.png" width="176" alt="INTIUM logo" />

  <h1>INTIUM</h1>
  <strong>Independent Initialization and Runtime Management System</strong>
  <br />
  <sub>One control plane. A predictable start.</sub>
  <br /><br />

  <a href="https://github.com/irahax/INTIUM/actions/workflows/ci.yml?query=branch%3Adevelopment%2Ffoundation"><img src="https://img.shields.io/github/actions/workflow/status/irahax/INTIUM/ci.yml?branch=development%2Ffoundation&style=flat-square&logo=githubactions&logoColor=white&label=build" alt="Build status" /></a>
  <img src="https://img.shields.io/badge/Rust-1.75%2B-B74141?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.75+" />
  <img src="https://img.shields.io/badge/platform-Linux-292932?style=flat-square&logo=linux&logoColor=white" alt="Linux" />
  <img src="https://img.shields.io/badge/license-MIT-292932?style=flat-square&logo=opensourceinitiative&logoColor=white" alt="MIT license" />
  <img src="https://img.shields.io/badge/stage-early_development-B74141?style=flat-square" alt="Early development" />

  <br /><br />
  <a href="#overview">Overview</a> &nbsp;·&nbsp;
  <a href="#foundation">Foundation</a> &nbsp;·&nbsp;
  <a href="#architecture">Architecture</a> &nbsp;·&nbsp;
  <a href="#compatibility">Compatibility</a> &nbsp;·&nbsp;
  <a href="#roadmap">Roadmap</a>
  <br /><br />
  <a href="ARCHITECTURE.md">Architecture</a> &nbsp;·&nbsp;
  <a href="SYSTEMD_COMPATIBILITY.md">Compatibility matrix</a> &nbsp;·&nbsp;
  <a href="ROADMAP.md">Roadmap</a> &nbsp;·&nbsp;
  <a href="THREAT_MODEL.md">Threat model</a>

</div>

---

> [!WARNING]
> **Early development — version 0.1.0.** INTIUM is not a production init system and is not ready to run as PID 1. The current daemon is an explicitly launched, unprivileged, read-only development endpoint. Do not install it as `/sbin/init`.

## <img src="assets/icons/overview.svg" width="22" height="22" align="absmiddle" /> &nbsp; Overview

INTIUM is an independent Linux initialization and service-management project written in Rust. Its central design rule is simple:

<div align="center">

### One authoritative manager owns lifecycle decisions.

</div>

Systemd ecosystem compatibility is an engineering constraint, not a marketing claim. Unit syntax, dependency semantics, service behavior, IPC, resource management, and userspace integration must each earn their status through implementation and tests. A directive recognized by the parser does **not** mean its runtime behavior is implemented.

The project prioritizes a small critical control plane, explicit state transitions, deterministic planning, bounded event delivery, and clearly documented safety boundaries.

## <img src="assets/icons/foundation.svg" width="22" height="22" align="absmiddle" /> &nbsp; Current foundation

The repository contains a working development foundation:

| Component | Current implementation |
|---|---|
| Unit model and parser | Conservative subset of `[Unit]`, `[Service]`, and `[Install]`. |
| Unknown directives | Preserved and reported; never silently treated as supported. |
| Dependency graph | Reference validation, ordering edges, cycle detection, deterministic topological batches. |
| Ordering semantics | `Requires=` and `Wants=` do not create ordering; `After=` and `Before=` do. |
| State engine | Checked transitions between explicit unit states. |
| Event engine | Bounded FIFO queue with explicit overflow reporting. |
| Journal | Versioned append-only records in the INTIUM-specific `INTIUMJ1` format. |
| Simulation | Deterministic planning without starting processes or changing host state. |
| Development tools | `intiumctl` for validation/planning and `intiumd` for a read-only Unix socket protocol. |

The foundation currently includes **18 focused regression tests**. Check [GitHub Actions](https://github.com/irahax/INTIUM/actions) for the latest CI result.

## <img src="assets/icons/architecture.svg" width="22" height="22" align="absmiddle" /> &nbsp; Architecture

This diagram describes the **existing development foundation**, not future or unimplemented runtime services.

```mermaid
flowchart TB
    Units["Unit files"] --> CLI["intiumctl<br/>validate · plan"]
    CLI --> Core["intium-core"]

    subgraph Foundation["Current core primitives"]
        Parser["Unit parser and validator"]
        Graph["Dependency graph and deterministic planner"]
        State["State engine"]
        Events["Bounded event queue"]
        Journal["Journal and simulator"]
    end

    Core --> Parser
    Core --> Graph
    Core --> State
    Core --> Events
    Core --> Journal

    CLI <-->|"Unix domain socket · read-only"| Daemon["intiumd"]
```

The longer-term design keeps lifecycle ownership centralized while separating meaningful subsystem boundaries: bootstrap, unit loading, transactions, process supervision, resources, IPC, compatibility, journaling, and recovery. These are design targets, not claims that those subsystems already exist. See [ARCHITECTURE.md](ARCHITECTURE.md).

## <img src="assets/icons/terminal.svg" width="22" height="22" align="absmiddle" /> &nbsp; Build and run

**Requirements:** Linux, stable Rust, Cargo, and Rust 1.75 or newer.

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --workspace
```

Validate and plan the included examples:

```sh
cargo run -p intiumctl -- validate examples/base.target examples/worker.service
cargo run -p intiumctl -- plan examples/base.target examples/worker.service
```

Run the read-only development daemon in one terminal:

```sh
cargo run -p intiumd -- --socket /tmp/intium-dev.sock
```

Then ping it from another:

```sh
cargo run -p intiumctl -- ping /tmp/intium-dev.sock
```

The daemon exposes only `PING`, `VERSION`, and a development-only `STATUS` response. It has no start, stop, restart, reload, or process-supervision commands. This protocol is **not** the systemd D-Bus API.

## <img src="assets/icons/compatibility.svg" width="22" height="22" align="absmiddle" /> &nbsp; Compatibility

Compatibility is tracked conservatively. This is a snapshot of the current foundation, not a promise of full systemd behavior.

| Area | Status | Boundary |
|---|---|---|
| Unit sections and selected directives | Partial | Basic parser subset; no full grammar or drop-in merging. |
| `Requires=` / `Wants=` | Partial | Parsed and reference-checked; no activation propagation. |
| `After=` / `Before=` | Partial | Deterministic ordering graph and cycle detection. |
| Service types and command directives | Partial | Syntax/model only; commands are never executed. |
| Targets | Partial | Recognized and included in planning. |
| Unknown directives | Implemented | Preserved and surfaced as warnings. |
| D-Bus, `sd_notify`, `libsystemd` ABI | Planned | No compatible interface yet. |
| cgroups v2, watchdogs, sandboxing | Planned | No resource enforcement or service isolation. |
| PID 1 and boot integration | Not implemented | No boot integration; unsafe as system init. |

See [SYSTEMD_COMPATIBILITY.md](SYSTEMD_COMPATIBILITY.md) for the detailed matrix.

## <img src="assets/icons/roadmap.svg" width="22" height="22" align="absmiddle" /> &nbsp; Roadmap

| Milestone | Focus |
|---|---|
| M0 · Foundation | Workspace, parser subset, graph planner, state/events, journal, simulator, CLI, CI. |
| M1 · Unit correctness | Full grammar work, drop-ins, specifiers, differential fixtures. |
| M2 · Transactions | Job lifecycle, ordering, cancellation, timeouts, recovery. |
| M3 · Process supervision | Safe spawning, reaping, signals, service types, restart behavior. |
| M4 · Linux resources | cgroups v2, accounting, activation, watchdogs. |
| M5 · Compatibility | D-Bus, `sd_notify`, ABI, CLI and userspace integrations. |
| M6 · Boot research | PID 1 behavior and QEMU-only boot validation. |

Milestones require implementation, tests, and an updated compatibility record. The detailed checklist is in [ROADMAP.md](ROADMAP.md).

## <img src="assets/icons/security.svg" width="22" height="22" align="absmiddle" /> &nbsp; Safety and scope

The current tools are for development and simulation. Unit command strings are parsed and retained, never executed. The daemon is unprivileged and read-only. There are no installation scripts or bootloader changes.

PID 1 experiments, privileged process management, cgroups, mounts, and shutdown behavior require separate review and isolated testing in a disposable virtual machine with a documented recovery path. Read [THREAT_MODEL.md](THREAT_MODEL.md) before working in those areas.

## <img src="assets/icons/contribute.svg" width="22" height="22" align="absmiddle" /> &nbsp; Contributing

INTIUM is early-stage systems software. Contributions should include focused tests, state their compatibility impact, and document anything that cannot be tested locally. Start with [CONTRIBUTING.md](CONTRIBUTING.md).

## License

INTIUM is distributed under the MIT License. See [LICENSE](LICENSE).

---

<div align="center">

  <sub>Built with Rust · Designed for Linux · Developed in the open</sub>
  <br /><br />
  <a href="https://github.com/irahax/INTIUM">Repository</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/irahax/INTIUM/actions">CI</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/irahax/INTIUM/issues">Issues</a>

</div>
