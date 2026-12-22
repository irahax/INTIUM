# Changelog

All notable changes to INTIUM are documented here. The project is experimental; entries describe repository milestones and do not imply production readiness.

## Unreleased

- `intiumd` supervises user services: start, stop, restart, dependencies and ordering, restart policies, logs, enable, reload.
- `intiumctl` gained the matching commands.
- First third-party dependency: `signal-hook`, so services stop cleanly when the daemon is terminated.

## Unreleased

- Added repository community and security policies.
- Added structured issue and pull request templates.
- Enabled automated dependency update proposals for Cargo and GitHub Actions.
- Improved CI checks and Rust workspace package metadata.
- Corrected README references to the default branch.
- Hardened journal recovery with contiguous sequence validation and rollback after failed appends.
- Tightened unit-name and environment-key validation, and rejected invalid graph inputs before planning.
- Optimized deterministic dependency batching.
- Bounded local IPC requests, added explicit invalid-input responses, and made client failures non-fatal to the daemon.
- Made socket cleanup identity-aware and improved CLI error aggregation and ping validation.

## 0.1.0 — Development foundation

- Established the Rust workspace with the core library, CLI, and development daemon.
- Added conservative unit parsing and validation, dependency planning, state primitives, event queue, journal format, and simulation.
- Added architecture, compatibility, security, testing, and contributor documentation.

This entry records the initial development foundation, not a stable release.
