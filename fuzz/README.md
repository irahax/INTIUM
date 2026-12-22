# Fuzzing

A cargo-fuzz workspace is not configured yet. Priority targets are the unit parser and journal frame decoder. Fuzzing must be added before either parser or journal reader is exposed to a privileged runtime or untrusted remote input.
