# Development boundaries

The current milestone is designed to build and test without changing the machine's init system.

- intiumd is an ordinary user process and must be launched explicitly.
- The daemon protocol can start and stop the launching user's services. The daemon refuses root and PID 1.
- ExecStart= commands are executed by intiumd without a shell; `intium-core` and offline `intiumctl` commands never execute them.
- The simulator generates in-memory transition events only.
- The journal writes only to the path explicitly supplied to its library API.
- There are no install scripts (contrib/ holds an optional systemd *user* unit), init symlink changes, bootloader changes, or privileged setup steps.
- The repository has no command that installs INTIUM as /sbin/init.

Future privileged or boot-time features require a separate milestone, a threat-model update, and a disposable VM test plan.
