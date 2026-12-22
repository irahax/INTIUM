# INTIUM roadmap

Milestones are complete only when implementation, tests, and limitations have been reviewed.

## M0 — Repository foundation (current)
- [x] Stable Rust workspace without third-party runtime dependencies.
- [x] Unit parser subset and unsupported-directive diagnostics.
- [x] Dependency-reference validation and ordering graph.
- [x] Deterministic topological batches and cycle detection.
- [x] Checked lifecycle transitions and bounded event queue.
- [x] Append-only project journal and side-effect-free simulator.
- [x] Development CLI, read-only Unix socket daemon, documentation, and CI.
- [x] Execute CI on GitHub and inspect results.

## M1 — Model and parser correctness
- [ ] Formal unit grammar and supported-directive registry.
- [ ] systemd escaping, quoting, continuation, specifier, and drop-in behavior.
- [ ] Target and install transaction semantics.
- [ ] Differential fixtures against selected systemd releases.

## M2 — Runtime transaction engine
- [ ] Job transaction, cancellation, timeout, and conflict semantics.
- [ ] Bounded event-loop ownership and deterministic reconciliation.
- [ ] Recovery checkpoints and journal replay rules.
- [ ] Property-based and fuzz tests.

## M3 — Process supervision in isolation
- [x] Spawn/exec without a shell by default.
- [ ] Child reaping, signal forwarding, exit status, and restart policy. (Done for direct children in the user manager; no orphan adoption.)
- [ ] Incremental service type conformance tests.
- [ ] Unprivileged sandbox and disposable VM testing.

## M4 — Linux resource and activation primitives
- [ ] cgroups v2 ownership and delegation.
- [ ] Socket, timer, and path activation.
- [ ] Resource accounting and watchdogs.
- [ ] Mount, automount, and swap units.

## M5 — Compatibility interfaces
- [ ] D-Bus org.freedesktop.systemd1 surface and introspection fixtures.
- [ ] sd_notify and watchdog protocol.
- [ ] Selected libsystemd ABI exports with C conformance tests.
- [ ] systemctl behavior compatibility after transaction semantics stabilize.
- [ ] Journal, tmpfiles, sysusers, and userspace integration assessment.

## M6 — Boot and PID 1 research
- [ ] PID 1 threat model and failure-mode review.
- [ ] QEMU boot tests with serial console and recovery path.
- [ ] Signal handling, orphan reaping, mount setup, shutdown, and emergency behavior.
- [ ] Independent review before any installable init image.

No production-ready or stable compatibility claim is made before the relevant tests and review gates pass.
