# 002 - Progress

Updated: 2026-12-07 UTC

## State

Done, ready to merge. Code and tests done: `studio-core` (`project.rs`, `recent.rs`, `workspace.rs`,
errors `STU010` to `STU014`), `studio-app` (lib with `App`, start screen, name
dialog, project tree, menu). fmt, clippy, deny, all tests green on Linux.
Open: C14 (manual screenshot), docs, merge.

## Next step

C14, then `THIRD_PARTY.md`, `CHANGELOG.md`, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-07: `created` is a TOML string `"YYYY-MM-DD"`, not a TOML date.
  Simpler to read; the rd says only "UTC date".
- 2026-12-07: `STU012` with reason: base text, then ` : <reason>`, as the rd
  says literally, also when the file exists but is broken.
- 2026-12-07: project names: "letters, digits" = Unicode `char::is_alphanumeric`
  (`Lüfter 2` is valid). Reserved names compared case-insensitively.
- 2026-12-07: a path that exists but is no folder (a file) gives `STU011`.
- 2026-12-07: recent list file: `<config>/mspice-studio/studio-recent.toml`,
  key `projects`. Config folder: `APPDATA` (Windows),
  `~/Library/Application Support` (macOS), `XDG_CONFIG_HOME` or `~/.config`.
  No `dirs` crate: fewer dependencies (`option-ext` would be MPL-2.0).
- 2026-12-07: flow "New project": folder dialog first, then a modal asks the
  name. Cancel in the folder dialog changes nothing (C15).
- 2026-12-07: logic of the flows in `studio_core::Workspace`; trait
  `FolderDialog` in `studio-core` (R7). `studio-app` got a `lib.rs` so GUI
  tests can use `App`.
- 2026-12-07: GUI tests with `Harness::new_ui_state` and `App::show`, no
  `eframe` feature of `egui_kittest` needed.
- 2026-12-07: `pin-project-lite` 0.2.18 is yanked (already on `dev`);
  `cargo update -p pin-project-lite` to 0.2.19 so `cargo deny check` passes.
- 2026-12-07: read-only test (C9) uses Unix permissions; on Windows a file as
  parent gives `STU014` instead (`readonly_parent_is_a_file`, all platforms).

## Ideas

## Rejected approaches

- `dirs` crate for the config folder: adds `option-ext` (MPL-2.0) for three
  lines of code.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (Linux) | all ok: project 17, recent 4, workspace 5, gui 7, plus old tests |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo fmt --check` | exit 0 |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --workspace --release --locked` (Linux, after `origin/dev` merge) | 45 passed, 0 failed, 0 ignored |
| C1 to C13, C15 one by one (`--test <file> <filter>`) | all `ok`, each filter runs 1 to 6 tests |
| C14 manual (Linux, KDE): start screen, recent list with a missing entry, open from list, tree | screenshots taken, window close exit code 0 |

## Test changes

None.

## Open problems

- Local Rust 1.97.0; CI uses 1.100.0.
