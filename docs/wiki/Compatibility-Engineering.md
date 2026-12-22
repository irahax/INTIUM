# Compatibility Engineering

Compatibility is behavioral. Parsing a directive is not proof that runtime semantics exist.

## Status vocabulary

- **Implemented:** behavior exists and has targeted tests for the stated boundary.
- **Partially implemented:** only a subset or model/parser primitive exists.
- **Planned:** design target; code absent.
- **Unsupported:** outside the current compatibility scope.

## Evidence required

Every new claim must name the systemd reference version, source behavior, supported grammar, start/stop semantics, dependency and failure behavior, diagnostics, positive/negative fixtures, conformance results, and known deviations.

## Semantic invariants

- Requires does not imply After.
- Wants does not imply After.
- After expresses ordering, not dependency by itself.
- Before expresses reverse ordering.
- Parser recognition is not execution support.
- A systemctl-like command name does not prove systemctl compatibility.
- INTIUMJ1 is not systemd journal format.
- A text socket protocol is not D-Bus.

## Staged compatibility

1. Unit grammar and normalized model.
2. Transaction and process lifecycle semantics.
3. D-Bus org.freedesktop.systemd1.
4. sd_notify and watchdog protocol.
5. Selected libsystemd ABI with C tests.
6. cgroups v2 and resource control.
7. CLI and userspace integration.
8. Journal, tmpfiles, sysusers, and related services.

Pin reference versions and compare normalized behavior, not incidental log formatting. Update `SYSTEMD_COMPATIBILITY.md` for every behavior change.
