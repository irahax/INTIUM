# Testing

## Workspace checks

```sh
cargo fmt --all -- --check
cargo test --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets
cargo build --locked --workspace
cargo doc --locked --workspace --no-deps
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
| Journal | Header, append, contiguous sequence recovery, failed-append rollback, truncation, size limits |
| Protocol | Exact command framing, whitespace/multiline rejection, supported requests, read-only refusal |
| Daemon | Permissions, existing path refusal, request size, invalid UTF-8, per-client failures, identity-aware cleanup |
| CLI | Aggregated invalid-file diagnostics, exit codes, deterministic dependency output, ping response validation |

Compatibility fixtures should pin systemd version, input, expected normalized result, diagnostics, and intentional deviations. Never report an unexecuted check as passing. QEMU boot testing is future work; do not test on the host boot path.
