# Unit parser scope (0.1.0)

The parser accepts basic UTF-8, line-oriented assignments under [Unit], [Service], and [Install]. Recognized directives are listed in SYSTEMD_COMPATIBILITY.md. Unknown keys in supported sections are stored as UnsupportedDirective values with source line numbers.

The parser does not implement the complete systemd grammar: drop-in merging, specifier expansion, environment-file expansion, full quoting and escaping, line continuations, generator output, and transient units are absent. Unknown sections are rejected; [Service] is rejected for non-service unit files.

Consumers must inspect UnitConfig::unsupported and UnitConfig::validate() before using parsed units in any future execution context.
