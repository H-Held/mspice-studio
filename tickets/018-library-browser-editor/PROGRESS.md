# 018 - Progress

## Done

- core: `library` module: scan (manifest patterns or folder walk), search,
  category tree, part editor model (`toml_edit`, layout kept), field line
  ranges, save with `.bak`, `mspice-libcheck` runner + JSON report, live
  check (300 ms debounce, background thread, temp copy with curve files),
  curve CSV preview, import keep/replace/rename. Errors `STU180` to `STU188`.
- app: menu bar **Library** toggles panel (left) + status bar (bottom);
  editor window; import window. `crates/studio-app/src/library.rs`.
- Tests: `crates/studio-core/tests/library.rs` (34 + 1 `#[ignore]` against
  real libcheck, passed locally with MSpice build), `crates/studio-app/tests/library.rs`
  (12 GUI tests, egui_kittest). Eval C1-C12 covered.
- Full run green (`cargo test --workspace --release --locked`), fmt, clippy
  1.100 (Docker), `cargo deny` ok.
- Docs: `docs/LIBRARY.md`, `docs/TESTING.md`, THIRD_PARTY, CHANGELOG (Y).

## Open

- Push of the branch, branch CI, merge into `dev` (push was blocked by the
  agent's permission check on 2026-12-11).
- Screenshot of the panel in `evidence/` (manual).

## Decisions (go to SUMMARY.md)

- Ticket says `mspice-libcheck --json`; real CLI is
  `mspice-libcheck check --format=json <file>`. Used the real CLI.
- "Schema fields" = the part's `[[parameters]]` entries; edited value is
  `default`; unit, `min`/`max`, `description` shown. Part header read-only.
  Reason: eval C3/C4/C12 name parameter fields; file format itself stays
  untouched by the form.
- "Table field" = `[[curves]]` with CSV file (no `l_vs_current` exists in
  the library; curves are the only tables). Preview only, no curve editing.
- Findings map to fields by line: libcheck reports file/line, no field path.
  A finding belongs to a field if its line lies between the field's
  `[[parameters]]` header and the next table header; others in "Other
  findings" with line.
- Save: `toml_edit` changes only values; layout, comments and field order
  of the file stay ("same formatting as the library"). Write access checked
  before `.bak`, so a read-only file gets no `.bak` and the edits stay.
- libcheck lookup: `mspice_path` (program or folder), `MSPICE_BIN`
  (program or folder), `PATH`. Library default: `library/` next to the
  programs or two levels up (cargo `target/release`).
- Import: new parts copied to the same relative path (free name `_2` on
  clash) with missing curve files; replace keeps `.bak`; rename writes
  `<id>.toml`; ids validated before any write (`STU185`, `STU186`).
- Extra codes in the reserved range: `STU183` libcheck failed, `STU184`
  cannot read part, `STU185` invalid id, `STU186` id taken, `STU187` cannot
  import, `STU188` cannot read curve.
- New deps: `toml_edit` 0.25.21 (already in lock, now direct), `serde_json`
  1.0.157 (+ `zmij`, `itoa`, MIT / MIT OR Apache-2.0). Test-only bin
  `fake-libcheck` in studio-core, same pattern as 004's `fake-engine`.

## Overlap with studio#004 (not merged)

- 004 adds `Settings.mspice_path` and File > Settings. After both are on
  `dev`: call `LibraryPanel::set_mspice_path(settings.mspice_path)` at start
  and after Settings save (studio-app `lib.rs`).
- studio-app `lib.rs`: 018 adds a field, two accessors, the menu bar button
  and one `self.library.show(...)` call before the central panel; expect
  small textual conflicts with 004 there. Core `error.rs`/`lib.rs`: 018
  inserts at other lines than 004.
- Release archive of MSpice has no `mspice-libcheck` (noted in docs/LIBRARY.md).
