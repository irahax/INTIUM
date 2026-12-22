# IPC Protocol

The development daemon exposes a small line-oriented Unix domain stream protocol. It is not systemd D-Bus.

## Transport
- Unix stream socket, mode 0600.
- One request per connection.
- One exact uppercase command per connection, optionally terminated by a single newline.
- Clients must half-close the write side after sending the request so the daemon can finish reading the frame.
- UTF-8 request, limited to 256 bytes.
- Read and write timeouts: 2 seconds.
- Oversized and invalid UTF-8 requests receive explicit errors.
- A failed or timed-out client connection does not terminate the daemon.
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
