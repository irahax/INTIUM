# User service manager

`intiumd` runs your own long-lived programs from unit files. It runs as your user, next to the system's init. It refuses to run as root or PID 1.

## Install

```sh
cargo install --locked --path binaries/intiumd
cargo install --locked --path binaries/intiumctl
mkdir -p ~/.config/intium
cp examples/user/hello.service ~/.config/intium/
intiumd &
intiumctl start hello.service
intiumctl logs hello.service
intiumctl enable hello.service   # start it whenever intiumd starts
```

To start `intiumd` at login, see `contrib/intiumd.service`.

## Files

| Purpose | Default |
|:--|:--|
| Units | `~/.config/intium/` |
| Logs and enabled list | `~/.local/state/intium/` |
| Control socket | `$XDG_RUNTIME_DIR/intium.sock` |

## Commands

`list`, `status [unit]`, `start`, `stop`, `restart`, `enable`, `disable`, `logs`, `reload`, `shutdown`, `ping`. Run `reload` after editing unit files; a running unit picks up changes when restarted. `start` returns once the request is accepted: check `status` for the result.

## Supported

- `.service` (`Type=simple`, `exec`, `oneshot`) and `.target`
- `ExecStart=`, `ExecStop=`, the `-` prefix, quoting and escapes (no shell)
- `Restart=`, `RestartSec=` (minimum 100 ms), a limit of 5 starts in 10 seconds
- `Environment=`, `WorkingDirectory=`, `RemainAfterExit=`
- `Requires=`, `Wants=`, `BindsTo=`, `PartOf=`, `Conflicts=`, `Before=`, `After=`, `OnFailure=`

## Differences from systemd and limits

- Units using `User=`, `Group=`, other service types or `%` specifiers (except `%%`) are refused.
- `$VARIABLE` is not expanded; use `/bin/sh -c '...'`.
- Other unknown directives, **including sandboxing ones, have no effect**. `status` lists them as warnings.
- There are no cgroups. Processes are tracked by process group, so a child that calls `setsid` escapes.
- `enable` keeps its own list; `[Install]` is not interpreted.
- `simple` services count as started as soon as they are spawned.
- Logs are plain files and are not rotated.
- If `intiumd` is killed with `SIGKILL`, its services keep running.
- Stopping uses the `kill` command, which must be on `PATH`.
