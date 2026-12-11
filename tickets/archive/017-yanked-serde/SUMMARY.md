# 017 - Summary

- Result: done. `Cargo.lock`: serde, serde_core, serde_derive 1.0.229
  (yanked) to 1.0.230 with `cargo update -p serde`; nothing else changed.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: commit `64d1df5` (no PROGRESS.md; one-step ticket)

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | 1.0.230 | newest serde 1.0, not yanked (crates.io API) |

## Rejected approaches

- `cargo update` of everything: R2 allows only the serde crates.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` | 45 passed, 0 failed (Linux) |
| `cargo deny --locked check` | CI of the ticket branch (see below) |
| C2: CI of `dev` `fd955f2` | `error[yanked]` serde 1.0.229, job red |
| C3: `git diff fd955f2 -- Cargo.lock` | only serde, serde_core, serde_derive |

## Test changes

None.

## Open points

None.
