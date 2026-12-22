# INTIUM threat model and safety boundaries

## Current posture

The current implementation is an unprivileged development library plus a per-user service manager. It refuses to run as root or PID 1 and does not mount or configure the host. It spawns and signals processes from the user's own unit files: write access to the unit directory or the socket means code execution as that user.

## Assets and trust boundaries

Assets include host bootability, unit configuration integrity, lifecycle state ownership, journal integrity, and local IPC access control. Unit files, socket clients, and journal files are untrusted input. Future generators, environment files, and executables create additional trust boundaries.

## Mitigations present

- Commands run without an implicit shell, each in its own process group; units asking for another user are refused.
- Unknown directives are preserved and surfaced as warnings.
- Malformed assignments and unsupported sections return explicit parser errors.
- Graph resolution is deterministic and detects cycles.
- Event queues have fixed capacity and explicit overflow behavior.
- Journal frames have a versioned header, size ceiling, and truncation checks.
- IPC requests are limited to 256 bytes and parsed as one exact command; read/write timeouts and explicit invalid-input responses bound client handling.
- Socket permissions are owner-only (0600), and cleanup checks the original socket's device/inode before unlinking.
- Existing filesystem paths are never removed or overwritten during daemon startup; shutdown removes only the socket inode created by this daemon.
- Unsafe Rust is forbidden by workspace lint configuration.
- Build and test instructions do not modify host boot or service configuration.

## Not yet covered

- Authentication beyond local filesystem permissions and D-Bus peer credentials.
- cgroup policy, namespaces, capabilities, seccomp, and resource isolation.
- PID 1 crash handling, emergency behavior, shutdown ordering, and orphan reaping.
- Journal tamper evidence, rotation, quotas, retention, and crash repair.
- Full systemd parser differential behavior.

## Mandatory safeguards

1. Never test an experimental init by replacing /sbin/init or modifying the host bootloader.
2. Process-management tests must run unprivileged in a disposable sandbox.
3. PID 1 experiments must use a disposable QEMU VM with serial console and a verified recovery path.
4. Privileged operations must be capability-scoped and reviewed.
5. Fuzz parsers and journal readers before privileged exposure.
6. A failed manager must not leave the machine without a documented recovery route.
