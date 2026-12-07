# Third-party components

Direct packages and all packages with a licence exception. Full list with exact
versions: [Cargo.lock](Cargo.lock). Allowed licences: [deny.toml](deny.toml).

| Component | Version | Licence | Why |
|---|---|---|---|
| `eframe` (with `egui`, `wgpu`) | 0.37.0 | MIT OR Apache-2.0 | Window, GUI, rendering |
| `epaint_default_fonts` (through `egui`) | 0.37.0 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | Fonts built into the program. Licence exception: Henry, 2026-11-29 |
| `rfd` | 0.18.0 | MIT | Native folder dialog (Linux: XDG desktop portal, no GTK) |
| `toml` | 1.2.3 | MIT OR Apache-2.0 | Reads and writes `studio-project.toml` and `studio-recent.toml` |
| `egui_kittest` (tests only) | 0.37.0 | MIT OR Apache-2.0 | GUI tests without a window |
| `tempfile` (tests only) | 3.27.0 | MIT OR Apache-2.0 | Temporary folders in tests |

- **Releases:** ship the licence texts and notices of all included packages,
  also for the fonts (OFL-1.1, Ubuntu-font-1.0).
- **MPL-2.0:** only unmodified packages.
- **Clipboard:** the `eframe` feature `clipboard` is off. On Windows it adds
  `clipboard-win` and `error-code`, both BSL-1.0. Henry approved the exception
  for `clipboard-win` on 2026-11-29. `error-code` needs his decision before the
  feature is turned on.
