# Security Model

## Current posture

The prototype is unprivileged. It is not PID 1 and does not spawn or signal host processes, mount filesystems, change credentials, or manage cgroups.

## Untrusted inputs

Unit files, socket clients, request data, journal files, CLI paths, and arguments.

## Safeguards currently present

- Unit commands are retained, never executed.
- Unknown directives remain visible.
- Parser errors are explicit.
- Graph cycles are rejected.
- Event queue is bounded.
- Journal frames have size limits and strict decoding.
- IPC reads are capped at 4096 bytes.
- Socket mode is 0600.
- Existing paths are not replaced.
- Workspace lint forbids unsafe Rust.

These safeguards are not a complete security audit.

## Missing protections

No D-Bus peer policy, cgroup isolation, namespaces, capabilities, seccomp, service credentials, journal tamper evidence, or PID 1 crash recovery exists.

## Mandatory contributor rules

Never install as `/sbin/init`; never alter host bootloader or host service manager; keep process execution unprivileged until reviewed; use disposable VMs for PID 1 work; treat parser/IPC/journal as adversarial boundaries. See root `THREAT_MODEL.md`.
