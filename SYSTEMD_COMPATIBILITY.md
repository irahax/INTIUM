# systemd ecosystem compatibility matrix

This matrix describes the 0.1.0 development foundation. Syntax recognition does not imply runtime behavior. "Implemented" applies only to the exact behavior and test boundary stated here.

**Status:** Implemented = behavior exists and has targeted tests. Partially implemented = limited parsing/model/primitive exists. Planned = documented but absent. Unsupported = outside this prototype boundary.

| Area | Status | Current behavior / limitation |
|---|---|---|
| [Unit], [Service], [Install] sections | Partially implemented | Basic line-oriented parsing; no complete grammar, drop-ins, specifiers, or generator merge rules. |
| Description= | Implemented | Parsed and retained. |
| Requires=, Wants= | Partially implemented | Parsed and reference-checked; do not create ordering edges; no activation/failure propagation. |
| BindsTo=, PartOf=, Conflicts=, OnFailure= | Partially implemented | Parsed and reference-checked; lifecycle semantics are not executed. |
| After=, Before= | Partially implemented | Ordering edges, deterministic batches, and cycle detection; not full transaction semantics. |
| Type=simple, exec, oneshot, forking, dbus, notify, idle | Partially implemented | Values parsed; no process execution, forking detection, D-Bus readiness, sd_notify, or idle scheduling. |
| ExecStart=, ExecStop= | Partially implemented | Raw command strings retained; commands are never executed. |
| Restart= and basic service properties | Partially implemented | Limited parsing/validation only; no restart loop, credential switching, environment application, or working-directory enforcement. |
| Unknown directives | Implemented | Preserved and reported as warnings; never silently treated as implemented. |
| Targets | Partially implemented | Recognized and usable in graph planning; no target transaction execution. |
| Socket activation | Planned | No socket unit listener management or descriptor passing. |
| Timer activation | Planned | No calendar or monotonic timer engine. |
| Path activation | Planned | No filesystem watch integration. |
| Mount / automount / swap | Planned | No mount syscalls or swap management. |
| Slices / scopes | Planned | Unit names recognized where applicable; no cgroup hierarchy or scope ownership. |
| Device units | Planned | .device suffix recognized only; no udev/device-state integration. |
| sd_notify | Planned | No notification socket or protocol implementation. |
| org.freedesktop.systemd1 D-Bus API | Planned | No D-Bus service, methods, properties, or signals. |
| libsystemd public ABI | Planned | No exported C ABI or compatibility library. |
| cgroups v2 / resource accounting | Planned | No cgroup creation, delegation, accounting, or enforcement. |
| Watchdogs | Planned | No service or manager watchdog. |
| Service sandboxing | Planned | No namespaces, seccomp, capabilities, or filesystem restrictions. |
| Generators | Planned | No generator discovery or execution. |
| systemctl compatibility | Unsupported | intiumctl is a separate prototype CLI, not a systemctl replacement. |
| Journal interfaces | Unsupported | INTIUMJ1 is project-specific and not compatible with systemd journal files or APIs. |
| tmpfiles / sysusers | Planned | No filesystem provisioning or user/group management. |
| User/session manager and logind | Unsupported | No user manager or logind replacement. |
| udev/networkd/resolved/timedated/hostnamed | Unsupported | No replacement services or compatible APIs. |
| Initrd / boot integration | Unsupported | No boot integration; do not install as PID 1. |

## Compatibility policy

1. A parser accepting a directive does not mean the runtime implements it.
2. Every compatibility claim must name tested behavior, systemd version, and regression fixtures.
3. Unsupported directives must be reported or rejected where correctness requires it.
4. Requires= and Wants= must never imply After=. Ordering is expressed through ordering directives.
5. D-Bus and C ABI compatibility require conformance tests; matching command names is insufficient.
