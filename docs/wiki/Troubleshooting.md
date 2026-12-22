# Troubleshooting

## Cargo package not found
Run from the repository root and inspect `cargo metadata --no-deps --format-version 1`. Check the package name and workspace members.

## Unit parse error
Check UTF-8, section headers, assignment syntax, and whether `[Service]` is used only for service units. The parser is intentionally not full systemd grammar.

## Unknown directive
Expected behavior: unsupported keys are preserved and reported. Do not suppress the warning without implementing and testing semantics.

## Missing graph reference
The current graph expects all referenced units in the supplied file set. Pass the referenced files to `intiumctl plan`.

## Ordering cycle
Review Before/After edges. Do not turn Requires/Wants into ordering constraints to hide the cycle.

## Socket path already exists
Inspect with `ls -l` and `file`. The daemon refuses to replace existing paths. Verify no daemon owns a stale socket before removing it.

## Ping cannot connect
Check daemon process, matching socket path, filesystem permissions, and daemon stderr.

## Unsupported IPC request
The development daemon currently supports only `PING`, `VERSION`, and `STATUS`. Other request types are not implemented; use the documented protocol rather than assuming systemd or general-purpose IPC compatibility.

## Invalid journal
Preserve a copy. The reader rejects bad magic, frame lengths, truncation, invalid UTF-8, and trailing bytes. Do not edit bytes in place.

## CI failure
Reproduce the failing command locally and fix the earliest failure. Do not infer success from partial checks.
