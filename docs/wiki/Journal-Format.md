# Journal Format

## Scope

The current journal is project-specific and append-only. It is not compatible with systemd journal files, journald APIs, or journalctl.

## Frame layout

- 8-byte magic header: `INTIUMJ1`
- 4-byte big-endian frame length
- payload: sequence (u64), Unix milliseconds timestamp (u64), event length (u16), event UTF-8 bytes, detail length (u32), detail UTF-8 bytes

All integers use big-endian encoding. Record size is bounded. Readers reject malformed headers, invalid frame sizes, truncation, invalid UTF-8, non-contiguous sequence numbers, and trailing bytes. Opening a journal scans records one at a time and retains only the last sequence number for recovery; `read_all` intentionally materializes the requested record list. Append syncs record data before returning and rolls back a failed write where possible.

## Limitations

No rotation, retention, quota, tamper evidence, indexing, concurrent writer coordination, crash repair policy, or systemd journal compatibility.

Treat journal files as untrusted input. Format changes require versioning and fixtures. Implementation: `crates/intium-core/src/journal.rs`.
