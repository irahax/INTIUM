# Design Records

## DR-0001 — One lifecycle authority
**Status:** Accepted. A single manager owns committed unit and job lifecycle state. Subsystems may parse, plan, observe, persist, or execute work, but may not become competing state authorities.

## DR-0002 — Modular monolith first
**Status:** Accepted. Prefer meaningful internal module boundaries. Split processes only for a concrete isolation or compatibility requirement.

## DR-0003 — Compatibility claims require evidence
**Status:** Accepted. Parser recognition is not runtime support. Each claim needs a precise boundary and tests.

## DR-0004 — No host init replacement during development
**Status:** Mandatory. Host bootloader and init remain untouched. PID 1 experiments belong in disposable QEMU guests with a recovery path.

Add records sequentially. Include context, decision, alternatives, consequences, and status. Supersede old records explicitly rather than silently rewriting them.
