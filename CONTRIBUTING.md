# Contributing to INTIUM

INTIUM is an early-stage systems project. Correctness, explicit scope, and reviewability matter more than feature count.

## Development checks

Install stable Rust and Cargo, then run:

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --workspace
```

## Engineering rules

- Preserve one authoritative owner for lifecycle decisions.
- Avoid dependencies unless they provide a necessary, reviewable capability.
- Do not use shell evaluation for service commands by default.
- Keep unknown directives visible.
- Add regression tests for parser, state, graph, journal, and protocol changes.
- Keep deterministic outputs stable and bound queues, protocol frames, and records.
- Do not make compatibility or performance claims without reproducible tests.
- Do not change a contributor's host init, bootloader, mounts, or system services.

Pull requests should describe behavior changed, tests executed, tests not executable, compatibility impact, and any security implications. Privileged or PID 1 work requires a threat-model update and isolated test plan.
