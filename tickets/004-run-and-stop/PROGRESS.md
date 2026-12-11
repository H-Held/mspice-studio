# 004 - Progress

- Lock: 20261211T102708Z-351261c2, branch `ticket/004-run-and-stop`.

## Done

- `studio-core/src/run.rs`: `Runner` trait (`start`, `stop`, `poll`,
  `set_engine_setting`), `CliRunner` (own process `mspice run -o <result>
  <case>`), `find_engine`, `reserve_result`, `RunControl` (one run, start
  errors), `cases`, `results`. `settings.rs`: `Settings` (`mspice_path`) in
  `studio-settings.toml`. `error.rs`: `STU030` to `STU034`, exact texts.
- Test helper `src/bin/fake-engine.rs`: case file says `ok`, `sleep`, `hang`,
  `fail`, `tick`.
- `studio-app`: case list, Run, Stop, state line, result list, File >
  Settings (engine path). Polls per frame, repaint every 100 ms while running.
  Close project and dropping the app stop the run.
- Tests: `studio-core/tests/run.rs` (18 + 1 ignored), `studio-app/tests/gui.rs`
  (6 new). 70 pass, clippy 1.100 clean.
- C15 locally: `MSPICE_BIN=<MSpice dev 6611115>/target/release/mspice cargo
  test --release --locked -p studio-core --test run needs_engine -- --ignored`:
  1 passed (byte-identical CSV).

## Decisions and assumptions

| When | What | Why |
|---|---|---|
| 2026-12-11 | `mspice_path` lives in `studio-settings.toml` next to `studio-recent.toml`; small dialog File > Settings with one field | STU030 text names "Settings"; no settings ticket yet (assumed) |
| 2026-12-11 | Stop = immediate `Child::kill` (Windows `TerminateProcess`, Unix SIGKILL), not terminate plus kill after 2 s | no graceful signal without `unsafe` or a new crate; the engine writes nothing that needs a clean end, the partial file is removed anyway; C8 limit 3 s met (assumed) |
| 2026-12-11 | everything in `run.rs`, no `runner.rs` | one small module; the trait and its two users stay together |
| 2026-12-11 | result reserved as empty file with `create_new` before the start | no race between two runs in the same second; never overwrites (R3) |
| 2026-12-11 | case = file in `cases/` (hidden files skipped), list sorted by name; results = `*.csv` in `results/`, newest name first | ticket names no case format (assumed) |
| 2026-12-11 | `needs_engine_equals_cli` is `#[ignore = "needs the mspice program in MSPICE_BIN"]`; with `--ignored` and no `MSPICE_BIN` it fails with `MSPICE_BIN` | eval: not skipped silently. The ignore reason shows in every run; CI has no `mspice` and `.github/` is Henry's (precedent: `MSPICE_CPP` tests in MSpice) |
| 2026-12-11 | C13/C14 use an in-process fake runner, not `fake-engine` | `CARGO_BIN_EXE_*` exists only in the package of the binary; the process side (stop, no orphan) is tested in `studio-core` (`stop_hanging`, `drop_while_running_ends_the_process`) |
| 2026-12-11 | C16 = `compare_detects_one_changed_byte` on the comparison function | same function as in C15; no copy of the result needed |
| 2026-12-11 | test files start with `#![cfg(test)]` | helper functions outside `#[test]` may unwrap like tests (`clippy.toml` allow-*-in-tests) |

## Henry's answer (2026-12-11, written, relayed by Dennis)

- Assumptions a, b, d, e, f confirmed.
- b (Stop = immediate kill) is a deviation from R4 ("kill after 2 s"): to be
  named in SUMMARY.md as such.
- c: `#[ignore]` for `needs_engine_equals_cli` is enough for now; the CI step
  that builds MSpice comes later as its own ticket.
- Merge after C17. With it the GUI-to-engine connection is done.

## Open

- C17 manual screenshot (Run, Stop, Run again, result list).
