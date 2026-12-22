# Testing

## Workspace checks

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --workspace
```

## Test map

Most executable regression tests live beside their module in `crates/intium-core/src/`. `tests/fixtures/` contains inputs reserved for broader parser and compatibility coverage. Differential tests against systemd are not yet implemented.

## Minimum regression coverage

| Change | Cases |
|---|---|
| Parser | Valid/invalid input, line numbers, unknown keys, invalid sections |
| Graph | Missing refs, edge direction, stable output, cycles |
| State | Valid and rejected transitions |
| Events | Empty, capacity, FIFO, overflow |
| Journal | Header, append, sequence recovery, truncation, size limits |
| Protocol | Supported requests, unknown requests, read-only refusal |
| Daemon | Permissions, existing path refusal, size boundary, cleanup |
| CLI | Usage, invalid files, exit codes, deterministic output |

Compatibility fixtures should pin systemd version, input, expected normalized result, diagnostics, and intentional deviations. Never report an unexecuted check as passing. QEMU boot testing is future work; do not test on the host boot path.
