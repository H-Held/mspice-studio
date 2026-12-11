# 017 - Cargo.lock pins a yanked serde; cargo deny fails - Eval

## Setup

`cargo install cargo-deny --version 0.22.2 --locked` (as in CI).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo deny --locked check` | `advisories ok, bans ok, licenses ok, sources ok` |
| C2 | R1 | negative | same on `dev` `fd955f2` | `error[yanked]` for serde 1.0.229, exit 1 |
| C3 | R2 | positive | `git diff fd955f2 -- Cargo.lock` | only serde, serde_core, serde_derive versions changed |
| C4 | R2 | negative | `cargo test --workspace --release --locked` | all pass, no new build error |

## Required tests

- `all`

## Done when

- All checks pass; CI job "Dependencies and licences" green.
