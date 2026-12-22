# Development Workflow

## Before editing
1. Read the relevant handbook page and source module.
2. Check current compatibility status.
3. Identify the owner of state and data.
4. Write down invariants and failure cases.
5. Keep the patch scoped.

## Engineering rules
- One authoritative lifecycle owner.
- No empty crates or decorative abstractions.
- Avoid unnecessary dependencies.
- Bound parser, protocol, and journal inputs.
- Preserve deterministic output.
- Never silently reinterpret unsupported directives.
- Never execute unit commands in parser or simulator.
- Do not modify host system configuration.

## Before committing

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo test --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets
cargo build --locked --workspace
cargo doc --locked --workspace --no-deps
```

Document checks not run and why.

## Documentation checklist

- Verify documentation claims against the implementation and keep examples consistent with the current interface.
- Update relevant wiki page, compatibility matrix, architecture, threat model, roadmap, and tests when their boundaries change.

## Pull request contents

Explain problem, rationale, behavior, tests run, tests not run, compatibility impact, security implications, and follow-up work. A compiling patch is not automatically correct.

## Review and merge

- Keep each pull request focused on one independently understandable change.
- Ask a maintainer or another contributor to review changes that affect behavior, interfaces, security, or compatibility.
- Resolve review feedback and confirm required checks pass before merging.
- Do not merge a change when its behavior or test results are unclear.
- Prefer the repository's enabled merge strategy and keep the pull request description accurate.
