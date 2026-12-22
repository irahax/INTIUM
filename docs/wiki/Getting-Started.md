# Getting Started

> [!WARNING]
> These steps build and run development tools only. They do not install INTIUM, change the host init, modify bootloader configuration, or manage system services.

## Requirements
- Linux
- Stable Rust and Cargo
- Rust 1.75 or newer
- Git

The workspace currently has no third-party runtime dependencies.

## Checkout

```sh
git clone https://github.com/irahax/INTIUM.git
cd INTIUM
git switch development/foundation
```

## Verify

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --workspace
```

A check is successful only if it was actually executed. Capture complete output when a command fails.

## Validate and plan

```sh
cargo run -p intiumctl -- validate examples/base.target examples/worker.service
cargo run -p intiumctl -- plan examples/base.target examples/worker.service
```

Validation parses files. Planning prints deterministic topological batches. Neither activates units or executes command strings.

## Run the daemon

Terminal A:

```sh
cargo run -p intiumd -- --socket /tmp/intium-dev.sock
```

Terminal B:

```sh
cargo run -p intiumctl -- ping /tmp/intium-dev.sock
```

Expected response: `PONG`. Only PING, VERSION, and STATUS are supported. This is not a systemd-compatible manager.

## Cleanup

Stop the foreground daemon with Ctrl+C. If terminated uncleanly, inspect the socket path before removing anything. The daemon intentionally refuses to replace existing filesystem paths.

## Workspace map

- `crates/intium-core` — models and engine primitives.
- `binaries/intiumctl` — development CLI.
- `binaries/intiumd` — [user service manager](User-Service-Manager.md).
- `examples/` — sample unit files.
- `tests/fixtures/` — future compatibility fixtures.
- `docs/wiki/` — handbook source.
