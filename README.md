<div align="center">

  <img src="assets/1797937153157.png" width="184" alt="INTIUM logo" />

  <h1>INTIUM</h1>

  **Independent Initialization and Runtime Management System**

  *One control plane. A predictable start.*

  <p>
    <a href="https://github.com/irahax/INTIUM/actions/workflows/ci.yml?query=branch%3Adevelopment%2Ffoundation">
      <img src="https://img.shields.io/github/actions/workflow/status/irahax/INTIUM/ci.yml?branch=development%2Ffoundation&style=flat-square&logo=githubactions&logoColor=white&label=CI" alt="CI status" />
    </a>
    <img src="https://img.shields.io/badge/Rust-1.75%2B-B7410E?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.75 or newer" />
    <img src="https://img.shields.io/badge/platform-Linux-20232A?style=flat-square&logo=linux&logoColor=FCC624" alt="Linux" />
    <img src="https://img.shields.io/badge/license-MIT-20232A?style=flat-square&logo=opensourceinitiative&logoColor=white" alt="MIT license" />
    <img src="https://img.shields.io/badge/status-early_development-C58B2A?style=flat-square&logo=gitbook&logoColor=white" alt="Early development" />
  </p>

  <p>
    <a href="#overview">Overview</a> &nbsp;·&nbsp;
    <a href="#current-foundation">Foundation</a> &nbsp;·&nbsp;
    <a href="#architecture">Architecture</a> &nbsp;·&nbsp;
    <a href="#systemd-compatibility">Compatibility</a> &nbsp;·&nbsp;
    <a href="#roadmap">Roadmap</a> &nbsp;·&nbsp;
    <a href="#contributing">Contributing</a>
  </p>

  <p>
    <a href="ARCHITECTURE.md"><kbd>Architecture</kbd></a>
    <a href="SYSTEMD_COMPATIBILITY.md"><kbd>Compatibility matrix</kbd></a>
    <a href="ROADMAP.md"><kbd>Roadmap</kbd></a>
    <a href="THREAT_MODEL.md"><kbd>Threat model</kbd></a>
  </p>

</div>

---

> [!WARNING]
> **Early development — version 0.1.0.** INTIUM is not a production init system, does not replace systemd, and is not ready to run as PID 1. The current daemon is an explicitly launched, unprivileged, read-only development endpoint. **Do not install it as `/sbin/init`.**

## ✦ Overview

INTIUM is an independent Linux initialization and service-management project written in Rust. It is built around one central rule:

<div align="center">

### One authoritative manager owns lifecycle decisions.

</div>

Systemd ecosystem compatibility is a core engineering constraint, not a marketing checkbox. Unit syntax, dependency semantics, service behavior, IPC, resource management, and userspace integration must each earn their compatibility status through implementation and tests. A directive being recognized by the parser does **not** mean its runtime behavior is implemented.

The project prioritizes a small critical control plane, explicit state transitions, deterministic planning, bounded event delivery, and clearly documented safety boundaries.

## 🧩 Current foundation

The repository contains a working development foundation:

| Area | What is implemented |
|---|---|
| 🧾 **Unit model and parser** | Conservative subset of `[Unit]`, `[Service]`, and `[Install]`. |
| ⚠️ **Unknown directives** | Preserved and reported instead of being silently treated as supported. |
| 🕸️ **Dependency graph** | Reference validation, ordering edges, cycle detection, and deterministic topological batches. |
| ↕️ **Ordering semantics** | `Requires=` and `Wants=` do not create ordering; `After=` and `Before=` do. |
| 🔄 **State engine** | Checked transitions between explicit unit states. |
| 📬 **Event engine** | Bounded FIFO queue with an explicit overflow result. |
| 📓 **Journal** | Versioned, append-only records in the INTIUM-specific `INTIUMJ1` format. |
| 🧪 **Simulation** | Deterministic planning simulation without starting processes or changing host state. |
| ⌨️ **Development tools** | `intiumctl` for validation/planning and `intiumd` for a small read-only Unix socket protocol. |

The foundation currently has **18 focused regression tests**. The latest completed code validation ran formatting, tests, Clippy, and the workspace build successfully. Check the live [GitHub Actions runs](https://github.com/irahax/INTIUM/actions) for the current CI result.

## 🏗️ Architecture

The current implementation is intentionally smaller than the target architecture. The diagram below describes the **existing development foundation**, not future or unimplemented runtime services.

```mermaid
flowchart TB
    Units["Unit files"] --> CLI["intiumctl<br/>validate · plan"]
    CLI --> Core["intium-core"]

    subgraph Foundation["Current core primitives"]
        Parser["Unit parser<br/>and validator"]
        Graph["Dependency graph<br/>and deterministic planner"]
        State["State engine"]
        Events["Bounded event queue"]
        Journal["Journal and simulator"]
    end

    Core --> Parser
    Core --> Graph
    Core --> State
    Core --> Events
    Core --> Journal

    CLI <-->|"Unix domain socket<br/>read-only dev protocol"| Daemon["intiumd"]
```

The longer-term design keeps lifecycle ownership centralized while separating meaningful subsystem boundaries: bootstrap, unit loading, transactions, process supervision, resources, IPC, compatibility, journaling, and recovery. Those future boundaries are described in [ARCHITECTURE.md](ARCHITECTURE.md); they are not claims that those subsystems already exist.

## 🚀 Try the prototype

### Requirements

- Linux
- Stable Rust toolchain
- Cargo
- Rust **1.75** or newer

### Build and verify

Run the checks from the repository root:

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

Start the daemon in one terminal:

```sh
cargo run -p intiumd -- --socket /tmp/intium-dev.sock
```

Then ping it from another:

```sh
cargo run -p intiumctl -- ping /tmp/intium-dev.sock
```

The daemon exposes only `PING`, `VERSION`, and a development-only `STATUS` response. It has no start, stop, restart, reload, or process-supervision commands. Its protocol is **not** the systemd D-Bus API.

## 🔌 systemd compatibility

Compatibility is tracked conservatively. This is a snapshot of the 0.1.0 foundation, not a promise of full systemd behavior.

| Area | Status | Current boundary |
|---|---|---|
| Unit-file sections and selected directives | 🟡 Partial | Basic parser subset; no full grammar or drop-in merging. |
| `Requires=` / `Wants=` | 🟡 Partial | Parsed and reference-checked; no activation propagation. |
| `After=` / `Before=` | 🟡 Partial | Deterministic ordering graph and cycle detection. |
| Service types and command directives | 🟡 Partial | Syntax/model only; commands are never executed. |
| Targets | 🟡 Partial | Recognized and included in planning. |
| Unknown directives | 🟢 Implemented | Preserved and surfaced as warnings. |
| D-Bus, `sd_notify`, `libsystemd` ABI | 🔵 Planned | No compatible interface yet. |
| cgroups v2, watchdogs, sandboxing | 🔵 Planned | No resource enforcement or service isolation yet. |
| PID 1 and boot integration | ⛔ Not implemented | No boot integration; not safe to use as system init. |

The complete directive-by-directive matrix and compatibility policy live in [SYSTEMD_COMPATIBILITY.md](SYSTEMD_COMPATIBILITY.md).

## 🗺️ Roadmap

| Milestone | Focus |
|---|---|
| **M0 · Foundation** | Workspace, parser subset, graph planner, state/events, journal, simulator, CLI, CI. |
| **M1 · Unit correctness** | More complete grammar, drop-ins, specifiers, differential fixtures. |
| **M2 · Transactions** | Job lifecycle, ordering, cancellation, timeouts, recovery. |
| **M3 · Process supervision** | Safe spawning, reaping, signals, service types, restart behavior. |
| **M4 · Linux resources** | cgroups v2, accounting, activation, watchdogs. |
| **M5 · Compatibility** | D-Bus, `sd_notify`, ABI, CLI and userspace integrations. |
| **M6 · Boot research** | PID 1 behavior and QEMU-only boot validation. |

Each milestone is gated by implementation, tests, and an updated compatibility record. See [ROADMAP.md](ROADMAP.md) for the full checklist.

## 📂 Repository map

| Path | Purpose |
|---|---|
| `crates/intium-core/` | Shared models and development engine primitives. |
| `binaries/intiumctl/` | Validation and planning CLI. |
| `binaries/intiumd/` | Read-only development daemon. |
| `protocols/` | Development IPC protocol notes. |
| `schemas/` | Parser scope and schema documentation. |
| `examples/` | Small example unit files. |
| `tests/fixtures/` | Parser and graph fixtures. |
| `.github/workflows/` | GitHub Actions checks. |

## ⚙️ Engineering principles

1. **One lifecycle authority.** Subsystems may report facts or propose work; they do not become competing managers.
2. **Semantics before surface compatibility.** Matching names is not enough; behavior must match and be tested.
3. **Deterministic by default.** Planning and state changes should be understandable and reproducible.
4. **Bounded resources.** Queues, protocol messages, and journal records have explicit limits.
5. **No silent compatibility.** Unknown or incomplete behavior stays visible.
6. **No risky host experiments.** Development does not replace the host init, modify a bootloader, or alter system services.

## 🛡️ Safety and scope

The current tools are for development and simulation. Unit command strings are parsed and retained, never executed. The daemon is unprivileged and read-only. There are no installation scripts or bootloader changes.

PID 1 experiments, privileged process management, cgroups, mounts, and shutdown behavior require separate review and isolated testing in a disposable virtual machine with a documented recovery path. Read [THREAT_MODEL.md](THREAT_MODEL.md) and [docs/development-boundaries.md](docs/development-boundaries.md) before working in those areas.

## 🤝 Contributing

INTIUM is early-stage systems software. Contributions should include focused tests, state their compatibility impact, and document anything that cannot be tested locally. Start with [CONTRIBUTING.md](CONTRIBUTING.md).

## 📜 License

INTIUM is distributed under the **MIT License**. See [LICENSE](LICENSE).

---

<div align="center">

  <sub>Built with Rust · Designed for Linux · Developed in the open</sub>

  <br />

  <a href="https://github.com/irahax/INTIUM">Repository</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/irahax/INTIUM/actions">CI</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/irahax/INTIUM/issues">Issues</a>

</div>
