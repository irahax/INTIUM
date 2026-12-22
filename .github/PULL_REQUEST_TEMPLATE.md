## Summary

<!-- What changed and why? -->

## Implementation

<!-- Describe the behavior and important design decisions. -->

## Validation

- [ ] cargo fmt --all -- --check
- [ ] cargo test --workspace --all-targets
- [ ] cargo clippy --workspace --all-targets
- [ ] cargo build --workspace

Tests not run (with reason):

## Compatibility and safety

- [ ] Updated SYSTEMD_COMPATIBILITY.md if behavior or supported syntax changed.
- [ ] Updated current-status and roadmap documentation where needed.
- [ ] Reviewed security, resource-bound, and failure-mode implications.
- [ ] No host init, bootloader, mount, or service configuration is modified by this change.

## Documentation

- [ ] Public behavior and limitations are documented.
- [ ] Added or updated regression tests where applicable.
