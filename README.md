# INTIUM

**Independent Initialization and Runtime Management System** is an independent Linux init and service-management research project written in Rust.

INTIUM is being developed as a modular system with one authoritative lifecycle control plane. Compatibility with the systemd ecosystem is a first-class design constraint, but compatibility claims are made only when behavior has been implemented and tested.

> **Development status:** early, unprivileged foundation (0.1.0). This repository is not a replacement for systemd, is not ready to run as PID 1, and must not be installed as /sbin/init. The current daemon is a read-only development IPC endpoint; it does not start, stop, or supervise processes.

## Current foundation

- Dependency-free Rust workspace targeting stable Rust.
- Conservative parser for a documented subset of systemd-style unit files.
- Unknown directives are preserved and reported, never silently treated as implemented.
- Dependency-reference validation and deterministic ordering plans.
- Correct separation of Requires=/Wants= from After=/Before= ordering.
- Directed-cycle detection and stable topological batches.
- Checked lifecycle state table and bounded FIFO event queue.
- Versioned append-only development journal (not the systemd journal format).
- Side-effect-free simulation engine.
- intiumctl validation/planning CLI and read-only Unix socket daemon.
- Unit regression tests and GitHub Actions CI.

## Build

Requirements: stable Rust and Cargo (minimum Rust 1.75).

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --workspace
```

## Try the prototype

```sh
cargo run -p intiumctl -- validate examples/base.target examples/worker.service
cargo run -p intiumctl -- plan examples/base.target examples/worker.service
```

Run the read-only daemon in one terminal, then ping it from another:

```sh
cargo run -p intiumd -- --socket /tmp/intium-dev.sock
cargo run -p intiumctl -- ping /tmp/intium-dev.sock
```

The daemon uses an owner-only socket and refuses to replace an existing filesystem path. It exposes only PING, VERSION, and a development-only STATUS response.

## Engineering documents

- ARCHITECTURE.md — ownership model and subsystem boundaries.
- SYSTEMD_COMPATIBILITY.md — status matrix and precise limitations.
- ROADMAP.md — milestone gates.
- THREAT_MODEL.md — security boundaries and test isolation.
- CONTRIBUTING.md — development rules.
- protocols/intiumd-v1.md — temporary read-only protocol.
- docs/development-boundaries.md — host safety boundaries.

## Design constraints

1. PID 1 must remain small, predictable, and conservative.
2. One manager owns lifecycle decisions.
3. Dependency relations and ordering relations must not be conflated.
4. Unsupported behavior must remain visible.
5. Builds and tests must not modify host boot configuration or system services.
6. Correctness and recoverability take priority over benchmark claims.

## License

MIT. See LICENSE.
