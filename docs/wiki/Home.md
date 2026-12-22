# INTIUM Wiki

<div align="center"><img src="../../assets/1797937153157.png" width="140" alt="INTIUM logo"/>

# The INTIUM Handbook

**Independent Initialization and Runtime Management System**

*Understand the system. Verify the behavior. Never guess at lifecycle state.*

[Repository](https://github.com/irahax/INTIUM) · [Issues](https://github.com/irahax/INTIUM/issues) · [CI](https://github.com/irahax/INTIUM/actions)</div>

> [!WARNING]
> This handbook describes an early development prototype. INTIUM is not a production init system, does not run as PID 1, and must not replace the host init. The daemon is unprivileged and supervises only its own user's services ([guide](User-Service-Manager.md)).

The technical handbook for contributors: current behavior, architecture, debugging, and design constraints.

## Start here

| Goal | Page |
|---|---|
| Build and run | [Getting Started](Getting-Started.md) |
| Know what works | [Current Status](Current-Status.md) |
| Understand subsystem ownership | [Architecture](Architecture.md) |
| Unit syntax and parser limits | [Unit Files](Unit-Files.md) |
| Dependency order | [Dependencies and Ordering](Dependencies-and-Ordering.md) |
| Lifecycle states | [State Machine](State-Machine.md) |
| Event delivery | [Event Engine](Event-Engine.md) |
| Persistent records | [Journal Format](Journal-Format.md) |
| CLI and IPC | [CLI](CLI-Reference.md) · [IPC](IPC-Protocol.md) |
| Tests and failures | [Testing](Testing.md) · [Troubleshooting](Troubleshooting.md) |
| Trust boundaries | [Security Model](Security-Model.md) |
| Compatibility work | [Compatibility Engineering](Compatibility-Engineering.md) |
| Contributions | [Development Workflow](Development-Workflow.md) |

## Current status

| Subsystem | Reality |
|---|---|
| Unit parser | Conservative subset |
| Dependency graph | Reference checks, ordering, cycle detection, deterministic batches |
| State engine | In-memory checked transitions |
| Event engine | Bounded FIFO primitive |
| Journal | Project-specific append-only format |
| Simulator | Side-effect-free plan simulation |
| CLI | validate, plan, ping, version, help |
| Daemon | [User service manager](User-Service-Manager.md) |
| PID 1 | Not implemented |
| D-Bus / cgroups / sd_notify | Not implemented |

## Documentation rules

1. Separate implemented behavior from design intent.
2. Parser recognition is not runtime compatibility.
3. Compatibility claims require named versions and tests.
4. If code and docs disagree, verify tests and correct the docs or code.
5. Never test on the host boot path; use unprivileged tests and disposable VMs.

Full matrix: [SYSTEMD_COMPATIBILITY.md](../../SYSTEMD_COMPATIBILITY.md).
