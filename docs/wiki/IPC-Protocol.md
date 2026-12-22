# IPC Protocol

The development daemon exposes a small line-oriented Unix domain stream protocol. It is not systemd D-Bus.

## Transport
- Unix stream socket, mode 0600.
- One request per connection.
- UTF-8 request.
- Server reads at most 4096 bytes.
- Read timeout: 2 seconds.
- Existing filesystem paths are never replaced.

## Requests

| Request | Response |
|---|---|
| PING | PONG |
| VERSION | INTIUM/<version> |
| STATUS | development-only, pid1=false, process_supervision=false |
| Other | ERR unknown_command |

## Example

```sh
cargo run -p intiumd -- --socket /tmp/intium-dev.sock
cargo run -p intiumctl -- ping /tmp/intium-dev.sock
```

There are no start/stop/restart/reload/enable/mount commands. Future D-Bus compatibility requires a separately designed service with object model, methods, properties, signals, authorization, and conformance tests.

Implementation: `crates/intium-core/src/protocol.rs`, `binaries/intiumd/src/main.rs`.
