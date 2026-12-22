# INTIUM development IPC protocol v1

This interface is not the D-Bus org.freedesktop.systemd1 API and is not a stable integration surface.

## Transport

- Unix domain stream socket, mode 0600.
- A live socket or another file at the path is never replaced; a stale socket left by a crashed daemon is removed.
- One request per connection; UTF-8 text.
- Request size is capped at 256 bytes.

## Requests

`PING`, `VERSION`, `LIST`, `STATUS [unit]`, `START unit`, `STOP unit`, `RESTART unit`, `ENABLE unit`, `DISABLE unit`, `LOGS unit`, `RELOAD`, `SHUTDOWN`.

Failures are returned as `ERR <reason>`. Unit names must have a unit suffix and contain no path separators. Clients with access to the socket can start and stop the user's services.
