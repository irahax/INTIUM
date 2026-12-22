# INTIUM development IPC protocol v1

This temporary read-only interface is not the D-Bus org.freedesktop.systemd1 API and is not intended for external integrations.

## Transport

- Unix domain stream socket.
- Socket mode 0600.
- Existing filesystem paths are never replaced.
- One request per connection; UTF-8 text.
- Request size is capped at 4096 bytes.

## Requests

| Request | Response |
|---|---|
| PING | PONG |
| VERSION | INTIUM/<version> |
| STATUS | Development-only state with pid1=false and process_supervision=false |

All other input receives ERR unknown_command. There are no start, stop, restart, reload, enable, mount, or process-management commands.
