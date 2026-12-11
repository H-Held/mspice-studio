# 017 - Cargo.lock pins a yanked serde; cargo deny fails

- Status: in-progress
- Difficulty: easy (lock file update)
- Task: none
- Requested by: DennisPockrandt (found on CI of `dev` `fd955f2`)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/017-yanked-serde
- Merge into: dev
- Needs: none
- Related: none
- Decision: none
- Version impact: Z

## Goal

The job "Dependencies and licences" is red on every branch: `cargo deny`
reports `serde`, `serde_core` and `serde_derive` 1.0.229 as yanked. Green
again, so ticket merges show real problems.

## Requirements

- R1: `Cargo.lock` holds no yanked crate; `cargo deny --locked check` passes.
- R2: Only the serde crates change version (`cargo update -p serde`); no
  other dependency moves.

## Edge cases and errors

- The newest serde 1.0 is yanked too: pick the newest one that is not, note it.

## Affected areas

- `Cargo.lock`.

## Out of scope

- Other dependency updates, `deny.toml`.

## Decisions and assumptions

- 2026-12-11: created after CI run of `fd955f2` (job "Dependencies and
  licences": `error[yanked]` for serde, serde_core, serde_derive 1.0.229).
