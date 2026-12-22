<div align="center">

  <img src="assets/1797937153157.png" width="150" alt="INTIUM original logo" />
  <img src="assets/intium-banner.svg" width="100%" alt="INTIUM — Independent Initialization and Runtime Management System" />

  <a href="https://github.com/irahax/INTIUM/actions/workflows/ci.yml?query=branch%3Adevelopment%2Ffoundation"><img src="https://img.shields.io/github/actions/workflow/status/irahax/INTIUM/ci.yml?branch=development%2Ffoundation&style=for-the-badge&logo=githubactions&logoColor=white&label=CI" alt="CI" /></a>
  <img src="https://img.shields.io/badge/Rust-1.75%2B-B74141?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Linux-target-25252d?style=for-the-badge&logo=linux&logoColor=white" alt="Linux" />
  <img src="https://img.shields.io/badge/license-MIT-25252d?style=for-the-badge" alt="MIT" />
  <img src="https://img.shields.io/badge/status-early_development-B74141?style=for-the-badge" alt="Early development" />

  **Independent Initialization and Runtime Management System**

  *One control plane. A predictable start.*

  [Wiki](docs/wiki/Home.md) · [Architecture](ARCHITECTURE.md) · [Compatibility](SYSTEMD_COMPATIBILITY.md) · [Roadmap](ROADMAP.md) · [Security](THREAT_MODEL.md)

</div>

---

> [!WARNING]
> **Early development — version 0.1.0.** INTIUM is not a production init system and is not ready to run as PID 1. The current daemon is explicitly launched, unprivileged, and read-only. Do not install it as `/sbin/init`.

## Overview

INTIUM is an independent Linux initialization and service-management project written in Rust. It is designed around a small, auditable control plane and one authoritative owner for lifecycle decisions.

Systemd ecosystem compatibility is an engineering constraint, not a marketing claim. Every behavior must be implemented, tested, and documented before it can be called compatible.

## Current foundation

| Component | Current behavior |
|---|---|
| Unit parser | Conservative subset of `[Unit]`, `[Service]`, and `[Install]` |
| Validator | Selected checks; unsupported directives remain visible |
| Dependency graph | Reference checks, ordering edges, cycle detection, deterministic batches |
| State engine | Checked in-memory transitions |
| Event engine | Bounded FIFO queue with explicit overflow |
| Journal | Project-specific append-only `INTIUMJ1` records |
| Simulator | Side-effect-free plan simulation |
| `intiumctl` | Validate, plan, ping, version, help |
| `intiumd` | Read-only Unix socket protocol |

**This is a development foundation, not a bootable init system.** Process supervision, transaction execution, cgroups, D-Bus, service notifications, and PID 1 are not implemented.

## Architecture at a glance

```mermaid
flowchart TB
  Files["Unit files"] --> CLI["intiumctl"]
  CLI --> Core["intium-core"]
  CLI <-->|"read-only Unix socket"| Daemon["intiumd"]
  subgraph Foundation["Current foundation"]
    Parser["Unit parser"]
    Graph["Dependency planner"]
    State["State engine"]
    Events["Bounded event queue"]
    Journal["Append-only journal"]
    Sim["Simulator"]
  end
  Core --> Parser
  Core --> Graph
  Core --> State
  Core --> Events
  Core --> Journal
  Core --> Sim
```

## Quick start

**Requirements:** Linux, stable Rust, Cargo, Rust 1.75+.

```sh
git clone https://github.com/irahax/INTIUM.git
cd INTIUM
git switch development/foundation
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --workspace
```

Validate and plan examples:

```sh
cargo run -p intiumctl -- validate examples/base.target examples/worker.service
cargo run -p intiumctl -- plan examples/base.target examples/worker.service
```

Run the read-only daemon in one terminal:

```sh
cargo run -p intiumd -- --socket /tmp/intium-dev.sock
```

Ping it from another:

```sh
cargo run -p intiumctl -- ping /tmp/intium-dev.sock
```

The daemon supports only `PING`, `VERSION`, and `STATUS`. It has no service-control commands and is not the systemd D-Bus API.

## Documentation handbook

The [INTIUM Wiki](docs/wiki/Home.md) is the project's technical handbook.

| Area | Reference |
|---|---|
| Concepts | [Architecture](docs/wiki/Architecture.md), [Dependencies](docs/wiki/Dependencies-and-Ordering.md), [State machine](docs/wiki/State-Machine.md), [Event engine](docs/wiki/Event-Engine.md) |
| Configuration | [Unit files](docs/wiki/Unit-Files.md), [Compatibility engineering](docs/wiki/Compatibility-Engineering.md) |
| Interfaces | [CLI](docs/wiki/CLI-Reference.md), [IPC](docs/wiki/IPC-Protocol.md), [Journal](docs/wiki/Journal-Format.md) |
| Operations | [Getting started](docs/wiki/Getting-Started.md), [Testing](docs/wiki/Testing.md), [Troubleshooting](docs/wiki/Troubleshooting.md), [Security](docs/wiki/Security-Model.md) |
| Engineering | [Workflow](docs/wiki/Development-Workflow.md), [Design records](docs/wiki/Design-Records.md), [Glossary](docs/wiki/Glossary.md) |

## Compatibility snapshot

| Area | Status |
|---|---|
| Unit parsing / validation | Partial |
| Dependency and ordering planner | Partial |
| Process execution and supervision | Not implemented |
| Socket / timer / path activation | Planned |
| D-Bus `org.freedesktop.systemd1` | Planned |
| `sd_notify` / `libsystemd` ABI | Planned |
| cgroups v2 and resource enforcement | Planned |
| systemd journal compatibility | Unsupported in this prototype |
| PID 1 and boot integration | Not implemented |

See the [full compatibility matrix](SYSTEMD_COMPATIBILITY.md).

## Principles

- One authoritative lifecycle manager.
- Correct semantics before surface-level compatibility.
- Deterministic planning and explicit state transitions.
- Bounded queues, requests, and records.
- No silent acceptance of unsupported behavior.
- No host init or bootloader changes during development.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Development Workflow](docs/wiki/Development-Workflow.md). Every behavior change should include regression tests and an updated compatibility record.

<div align="center">

[Repository](https://github.com/irahax/INTIUM) · [Wiki](docs/wiki/Home.md) · [Issues](https://github.com/irahax/INTIUM/issues) · [Actions](https://github.com/irahax/INTIUM/actions)

<sub>Built with Rust · Designed for Linux · Developed in the open</sub>

</div>
