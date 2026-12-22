<div align="center">

  <img src="assets/1797937153157.png" width="190" alt="INTIUM original ampersand mark" />

  <h1>INTIUM</h1>
  <p><strong>Independent Initialization and Runtime Management System</strong></p>
  <p><em>One control plane. A predictable start.</em></p>

  <p>
    <a href="https://github.com/irahax/INTIUM/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/irahax/INTIUM/ci.yml?style=flat-square&logo=githubactions&logoColor=white&label=build" alt="Build status" /></a>
    <img src="https://img.shields.io/badge/Rust-stable-d94a4a?style=flat-square&logo=rust&logoColor=white" alt="Rust stable" />
    <img src="https://img.shields.io/badge/platform-Linux-292a31?style=flat-square&logo=linux&logoColor=white" alt="Linux" />
    <img src="https://img.shields.io/github/license/irahax/INTIUM?style=flat-square&color=292a31" alt="License" />
    <img src="https://img.shields.io/github/last-commit/irahax/INTIUM/main?style=flat-square&color=d94a4a" alt="Last commit" />
  </p>
  <p>
    <img src="https://img.shields.io/github/languages/top/irahax/INTIUM?style=flat-square&color=d94a4a" alt="Top language" />
    <img src="https://img.shields.io/github/languages/count/irahax/INTIUM?style=flat-square&color=292a31" alt="Language count" />
    <img src="https://img.shields.io/badge/stage-early%20development-d94a4a?style=flat-square" alt="Early development" />
  </p>

  <p>
    <a href="docs/wiki/Home.md">Documentation</a> ·
    <a href="ARCHITECTURE.md">Architecture</a> ·
    <a href="SYSTEMD_COMPATIBILITY.md">Compatibility</a> ·
    <a href="ROADMAP.md">Roadmap</a> ·
    <a href="THREAT_MODEL.md">Security</a> ·
    <a href="SECURITY.md">Security Policy</a> ·
    <a href="CODE_OF_CONDUCT.md">Code of Conduct</a>
  </p>

</div>

---

<table>
<tr><td bgcolor="#d94a4a">
<strong>DEVELOPMENT STATUS</strong>
</td></tr>
<tr><td bgcolor="#f8eeee">

**INTIUM is experimental and is not a production init system.** `intiumd` can supervise services for your own user account. It is not ready to run as PID 1. Never install it as `/sbin/init` or use it to replace your host's init system.

</td></tr>
</table>

## <img src="assets/icons/overview.svg" width="22" align="absmiddle" /> Overview

INTIUM is an independent Linux initialization and runtime-management project written in Rust. Its long-term goal is a small, auditable control plane with one authoritative owner for lifecycle decisions.

Systemd ecosystem compatibility is treated as an engineering requirement—not a badge or a promise. Each behavior must be implemented, tested, and documented before it is described as compatible.

## <img src="assets/icons/foundation.svg" width="22" align="absmiddle" /> What exists today

| Subsystem | Current capability |
|:--|:--|
| Unit parser | Conservative subset of `[Unit]`, `[Service]`, and `[Install]` |
| Validator | Selected checks; unknown directives remain visible |
| Dependency graph | Reference checks, ordering edges, cycle detection, deterministic batches |
| State engine | Checked in-memory transitions |
| Event engine | Bounded FIFO queue with explicit overflow |
| Journal | Project-specific append-only `INTIUMJ1` records |
| Simulator | Side-effect-free planning simulation |
| `intiumctl` | Validate, plan, and control a running `intiumd` |
| `intiumd` | [User service manager](docs/wiki/User-Service-Manager.md): start, stop, restart, dependencies, logs, enable |

<table>
<tr><td bgcolor="#d94a4a"><strong>IMPORTANT DISTINCTION</strong></td></tr>
<tr><td bgcolor="#f8eeee">

INTIUM supervises **user** services. It **does not** manage cgroups, expose systemd D-Bus, or boot a machine.

</td></tr>
</table>

## <img src="assets/icons/architecture.svg" width="22" align="absmiddle" /> Architecture

The current foundation is intentionally small. The target design keeps lifecycle decisions inside one manager and introduces subsystem boundaries only where they provide real value.

```mermaid
flowchart TB
  Files["Unit files"] --> CLI["intiumctl"]
  CLI --> Core["intium-core"]
  CLI <-->|"Unix control socket"| Daemon["intiumd"]
  subgraph Foundation["Implemented foundation"]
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

## <img src="assets/icons/terminal.svg" width="22" align="absmiddle" /> Quick start

**Requirements:** Linux, stable Rust, and Cargo (Rust 1.75 or newer).

```sh
git clone https://github.com/irahax/INTIUM.git
cd INTIUM
cargo fmt --all -- --check
cargo test --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets
cargo build --locked --workspace
cargo doc --locked --workspace --no-deps
```

Validate and inspect a deterministic plan:

```sh
cargo run -p intiumctl -- validate examples/base.target examples/worker.service
cargo run -p intiumctl -- plan examples/base.target examples/worker.service
```

Start the development daemon in one terminal:

```sh
cargo run -p intiumd -- --socket /tmp/intium-dev.sock
```

Ping it from another:

```sh
cargo run -p intiumctl -- ping /tmp/intium-dev.sock
```

To run real services, follow the [User Service Manager guide](docs/wiki/User-Service-Manager.md). The daemon protocol is not a systemd-compatible manager API.

## <img src="assets/icons/compatibility.svg" width="22" align="absmiddle" /> Compatibility snapshot

| Area | Status |
|:--|:--|
| Unit parsing and validation | <img src="https://img.shields.io/badge/PARTIAL-d99b35?style=flat-square" alt="Partial" /> |
| Dependency and ordering planner | <img src="https://img.shields.io/badge/PARTIAL-d99b35?style=flat-square" alt="Partial" /> |
| Process execution and supervision (user services) | <img src="https://img.shields.io/badge/PARTIAL-d99b35?style=flat-square" alt="Partial" /> |
| Socket, timer, and path activation | <img src="https://img.shields.io/badge/PLANNED-4777a8?style=flat-square" alt="Planned" /> |
| D-Bus `org.freedesktop.systemd1` | <img src="https://img.shields.io/badge/PLANNED-4777a8?style=flat-square" alt="Planned" /> |
| `sd_notify` and `libsystemd` ABI | <img src="https://img.shields.io/badge/PLANNED-4777a8?style=flat-square" alt="Planned" /> |
| cgroups v2 and resource enforcement | <img src="https://img.shields.io/badge/PLANNED-4777a8?style=flat-square" alt="Planned" /> |
| systemd journal compatibility | <img src="https://img.shields.io/badge/UNSUPPORTED-777777?style=flat-square" alt="Unsupported" /> |
| PID 1 and boot integration | <img src="https://img.shields.io/badge/NOT%20IMPLEMENTED-777777?style=flat-square" alt="Not implemented" /> |

See the [full compatibility matrix](SYSTEMD_COMPATIBILITY.md) for details and boundaries.

## <img src="assets/icons/overview.svg" width="22" align="absmiddle" /> Documentation

The repository includes a version-controlled technical handbook. It is the first place to look when investigating behavior, debugging a failure, or contributing a subsystem.

| Guide | Contents |
|:--|:--|
| [Getting Started](docs/wiki/Getting-Started.md) | Build, run, validate, and plan |
| [Architecture](docs/wiki/Architecture.md) | Current modules and intended control plane |
| [Unit Files](docs/wiki/Unit-Files.md) | Parser scope, recognized keys, limitations |
| [Dependencies and Ordering](docs/wiki/Dependencies-and-Ordering.md) | Correct dependency and ordering semantics |
| [State Machine](docs/wiki/State-Machine.md) | Lifecycle states and transitions |
| [Event Engine](docs/wiki/Event-Engine.md) | Bounded event delivery |
| [Journal Format](docs/wiki/Journal-Format.md) | Record layout and validation |
| [IPC Protocol](docs/wiki/IPC-Protocol.md) | Development socket protocol |
| [CLI Reference](docs/wiki/CLI-Reference.md) | Available commands |
| [Testing](docs/wiki/Testing.md) | Test strategy and regression coverage |
| [Troubleshooting](docs/wiki/Troubleshooting.md) | Common development failures |
| [Security Model](docs/wiki/Security-Model.md) | Trust boundaries and safeguards |
| [Compatibility Engineering](docs/wiki/Compatibility-Engineering.md) | How compatibility is evaluated |
| [Development Workflow](docs/wiki/Development-Workflow.md) | Contributor workflow and quality gates |
| [Design Records](docs/wiki/Design-Records.md) | Accepted architecture decisions |
| [Glossary](docs/wiki/Glossary.md) | Project terminology |

**Start with the [Wiki Home](docs/wiki/Home.md)** for the complete handbook index.

## Project policies

- [Contributing](CONTRIBUTING.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Support](SUPPORT.md)
- [Security Policy](SECURITY.md) · [Threat Model](THREAT_MODEL.md) · [Accessibility](ACCESSIBILITY.md)
- [Release Process](RELEASE_PROCESS.md)

## <img src="assets/icons/roadmap.svg" width="22" align="absmiddle" /> Engineering principles

- One authoritative lifecycle manager.
- Correct semantics before surface-level compatibility.
- Deterministic planning and explicit state transitions.
- Bounded queues, requests, and records.
- Unsupported behavior must remain visible.
- No host init or bootloader changes during development.

## <img src="assets/icons/contribute.svg" width="22" align="absmiddle" /> Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Development Workflow](docs/wiki/Development-Workflow.md). Changes to behavior should include regression tests and an updated compatibility record.

---

<div align="center">

  <strong>INTIUM</strong><br/>
  <sub>Built with Rust · Designed for Linux · Developed in the open</sub><br/><br/>
  <a href="https://github.com/irahax/INTIUM/issues">Report an issue</a> ·
  <a href="https://github.com/irahax/INTIUM/actions">CI workflows</a> ·
  <a href="docs/wiki/Home.md">Read the handbook</a>

</div>
