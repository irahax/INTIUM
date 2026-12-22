# Release Process

INTIUM has not declared a stable release. A version tag must not be interpreted as a production-readiness claim.

## Before creating a release

- Confirm the intended milestone and update ROADMAP.md.
- Review README.md, docs/wiki/Current-Status.md, and SYSTEMD_COMPATIBILITY.md for accuracy.
- Run the full local quality gate:

  ```sh
  cargo fmt --all -- --check
  cargo test --workspace --all-targets
  cargo clippy --workspace --all-targets
  cargo build --workspace --release
  ```

- Verify that CI passed on the exact commit.
- Review dependency changes and security advisories.
- Update release notes with implemented behavior, known limitations, and upgrade or rollback guidance.
- Confirm that no installation step can silently replace the host init system.

## Versioning

Until the project publishes its first stable release, versions are development milestones. Use annotated tags with a leading v only when the maintainer intentionally prepares a public release (for example, v0.1.0).

Do not use a stable compatibility or production-ready label unless the corresponding implementation, tests, documentation, and review gates have passed.

## Release artifacts

Any future binary artifacts must identify the source commit, target triple, build toolchain, and checksum. Reproducibility and provenance requirements must be documented before distributing privileged or boot-critical binaries.
