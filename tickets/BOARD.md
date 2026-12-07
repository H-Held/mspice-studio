# Ticket board

Last updated: 2026-12-07. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 003 | [Import buttons: KiCad files, libraries, cases](003-import-files/rd.md) | ready | hard | - | dev | studio#002 (done) |
| 004 | [Run a simulation case and stop it](004-run-and-stop/rd.md) | ready | hard | - | dev | studio#002 (done) |
| 005 | [Live progress bar with pattern and cache status](005-progress-display/rd.md) | blocked | hard | - | dev | studio#004: runner on `dev`; MSpice#019: `--progress=json` |
| 006 | [CPU core slider, per project](006-core-slider/rd.md) | blocked | medium | - | dev | studio#004: runner on `dev`; MSpice#008: `--threads` on MSpice `dev` |
| 007 | [Version compatibility check MSpice and emu](007-compat-check/rd.md) | blocked | hard | - | dev | MSpice#020: `--version --json` (ready); emu#003: `--version --json` (ready since MSpice#004 merged); studio#004: runner on `dev` |

## Can start now

- 003, 004: studio#002 merged on 2026-12-07.

## Waiting (and why)

- 005: needs 004 and MSpice#019 (progress JSON with patterns and cache).
  The MSpice ticket number is a placeholder, Henry replaces it.
- 006: needs 004 and MSpice#008 (`--threads`). MSpice#008 itself waits for
  MSpice#006 (sparse LU).
- 007: needs MSpice#020 and emu#003 (both ready) and 004.

MSpice#002 is done (2026-12-02). New feature tickets need no `Needs: MSpice#002`.

## Stale locks

None.

## Open decisions

None.

## Test changes

Entries stay after archiving.

- 007 will change `crates/studio-core/tests/about.rs` (expected engine line
  depends on probe state). Row in `docs/TEST_CHANGES.md` comes with that ticket.
