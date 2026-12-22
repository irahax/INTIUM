# Glossary

| Term | Meaning |
|---|---|
| Authoritative manager | Sole future owner of committed unit/job lifecycle state |
| Unit | Named configuration object such as service or target |
| Dependency | Relation affecting transaction pull-in or failure behavior |
| Ordering edge | Directed constraint on processing order |
| Job | Future request to change a unit |
| Transaction | Coordinated set of jobs and dependency/failure semantics |
| Topological batch | Stable group without ordering edge among members |
| Event | Message about observed or requested state change |
| Bounded queue | Queue with fixed capacity and explicit overload behavior |
| Journal | Append-only record stream |
| Readiness | Evidence a service reached its usable state |
| PID 1 | First userspace process in a Linux PID namespace |
| sd_notify | systemd notification protocol for readiness/watchdog |
| cgroups v2 | Linux resource-control hierarchy |
| D-Bus | Message bus; systemd manager API is org.freedesktop.systemd1 |
| Compatibility fixture | Reproducible input and expected behavior |
