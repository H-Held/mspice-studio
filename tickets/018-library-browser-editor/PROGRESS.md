# 018 - Progress

## Done

- core: `library` module: scan (manifest patterns or folder walk), search,
  category tree, part editor model (`toml_edit`, layout kept), field line
  ranges, save with `.bak`, `mspice-libcheck` runner + JSON report, live
  check (300 ms debounce, background thread, temp copy with data files),
  curve CSV preview, import with keep/replace/rename. Errors `STU180` to
  `STU188`. Tests `crates/studio-core/tests/library.rs` (fake bin
  `fake-libcheck`), one `#[ignore]` test against the real libcheck (passed
  locally with MSpice `dev` build).

## Open

- app: library panel, part editor window, import dialog, GUI tests.
- docs, CHANGELOG, THIRD_PARTY (`serde_json`, `toml_edit`).

## Overlap with studio#004 (not merged)

- 004 adds `Settings.mspice_path` and File > Settings. 018 finds libcheck by
  `mspice_path` (when wired), `MSPICE_BIN`, `PATH`. After both are on `dev`:
  pass `Settings.mspice_path` to the library panel.
- `error.rs`, `lib.rs` (core): 018 inserts at other lines than 004.
