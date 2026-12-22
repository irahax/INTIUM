# Unit Files

## Parser scope

The parser accepts a conservative line-oriented subset of `[Unit]`, `[Service]`, and `[Install]`. It is not a complete systemd parser.

Unknown keys in supported sections are preserved with section, key, value, and source line. Unknown sections are rejected. `[Service]` on a non-service unit is rejected.

## Recognized suffixes

`.service`, `.target`, `.socket`, `.timer`, `.path`, `.mount`, `.automount`, `.swap`, `.slice`, `.scope`, and `.device` map to model kinds. Recognition does not imply runtime support.

## Service model

The model includes service type, raw ExecStart/ExecStop strings, restart policy and delay, user/group, working directory, environment assignments, and RemainAfterExit.

**None of these fields cause process execution.** Command strings are stored, never executed. Identity, environment, restart, and readiness behavior are not enforced.

## Install model

WantedBy, RequiredBy, Alias, Also, and DefaultInstance are modeled as data only. There is no enable/disable or symlink management.

## Missing grammar features

Drop-in merging, specifier expansion, full escaping and quoting, line continuation, environment-file expansion, generators, transient units, and full systemd grammar are absent.

## Adding a directive

Define syntax and validation, add positive and negative fixtures, specify interactions, test against a pinned systemd version, and update the compatibility matrix.
