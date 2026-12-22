# CLI Reference

The current `intiumctl` is a development tool, not a systemctl replacement.

| Command | Behavior |
|---|---|
| `validate FILE...` | Parse and validate supplied files |
| `plan FILE...` | Validate, build graph, print deterministic batches |
| `ping [SOCKET]` | Send PING; default socket is /tmp/intium.sock |
| `version` | Print version |
| `help` | Print usage |

The CLI exits with status 2 on top-level errors. There are no service activation, enablement, reload, logs, mount, or shutdown commands.
