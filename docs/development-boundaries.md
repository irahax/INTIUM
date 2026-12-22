# Development boundaries

The current milestone is designed to build and test without changing the machine's init system.

- intiumd is an ordinary user process and must be launched explicitly.
- The current daemon protocol is read-only.
- ExecStart= text is parsed and retained, never executed.
- The simulator generates in-memory transition events only.
- The journal writes only to the path explicitly supplied to its library API.
- There are no install scripts, service files, init symlink changes, bootloader changes, or privileged setup steps.
- The repository has no command that installs INTIUM as /sbin/init.

Future privileged or boot-time features require a separate milestone, a threat-model update, and a disposable VM test plan.
