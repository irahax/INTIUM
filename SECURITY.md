# Security Policy

## Project status

INTIUM is experimental software under active development. It is not a production init system and must not be installed as PID 1 or used to replace a host's existing init system.

## Reporting a vulnerability

Please do not publish exploitable details in a public issue or pull request.

Use GitHub's **Report a vulnerability** feature on the repository's Security tab when private vulnerability reporting is available. If that option is unavailable, contact the repository maintainer privately through their GitHub profile and ask for a secure reporting channel.

Include, where possible:
- A concise description of the affected component and impact.
- The commit, version, or branch you tested.
- Reproduction steps in a disposable, unprivileged environment.
- Relevant logs with secrets and personal information removed.
- Any known workaround.

Please allow time for triage and coordinated remediation before public disclosure. Do not test against systems you do not own or have explicit permission to assess.

## Supported versions

There are currently no stable or production releases. Security fixes are evaluated against the current main branch. No support-time guarantee is implied.

## Scope and safety

The current development daemon is intended to be explicitly launched by an unprivileged user and runs the commands in that user's unit files. Its control socket (mode 0600) can start and stop those services, so anyone who can write the unit directory or reach the socket can run code as that user. Do not assume future privileged or PID 1 components inherit this security posture; those components require separate review and documentation.
