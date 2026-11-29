# 001 - Progress

Updated: 2026-11-29

## State

All requirements implemented. All checks in `eval.md` run locally on Windows
with the GNU toolchain.

## Next step

Write `SUMMARY.md`, archive, merge into `dev` locally. Push only after Henry's
release.

## Decisions and assumptions

- 2026-11-29: no lock, because the remote has no branches yet.
- 2026-11-29: eframe feature `clipboard` off. Not needed yet, and it would bring
  `error-code` (BSL-1.0), which needs Henry's decision.
- 2026-11-29: caller passes the supported MAJOR, because no real engine or API
  version exists yet.
- 2026-11-29: menu entries are disabled when their action is not available. The
  state check stays, independent of the GUI.
- 2026-11-29: the console window stays in release builds, so start errors are
  visible. Change it before the first installer.
- 2026-11-29: `multiple-versions = "allow"`, because the GUI dependencies bring
  several versions of some packages. Not a licence rule.

## Ideas

- Before S2: check that the `egui_plot` version matches `egui` 0.37.

## Rejected approaches

- `u32::from_str` alone for versions: accepts `+1` and `01`.
- Feature `clipboard` with a second exception: not approved, not needed.

## Tests

Tests were written first. RED: 9 of 9 in `studio-core` and 1 of 1 in
`mspice-studio` failed.

| Command | Result (summary line) |
|---|---|
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --release --locked` (3 runs) | 10 passed, 0 failed each time |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 10 passed, 0 failed |
| `cargo deny --locked check` | `advisories ok, bans ok, licenses ok, sources ok` |
| C7: real start, normal close | title `MSpice Studio`, exit code 0, screenshot shows "File" and "Help" |
| Extra: real menus through UI Automation (About, Close, Quit) | both lines shown, dialog closed, exit code 0 |
| C8: start with `WGPU_BACKEND=noop` | exit code 1, `error STU004: cannot start: WGPU error: Failed to create surface for any enabled backend: {}`, no process left |
| C10: copy without the exception, `cargo deny --locked check licenses` | exit 4, only `epaint_default_fonts` rejected |
| C12: copy with a wrong engine line in the test | 1 failed on its assertion |

Times: each test binary finished in 0.00 s in 3 runs. So every single test is
`fast`.

## Test changes

None.

## Open problems

- CI not tested. It runs only after the first push.
- Linux, macOS and the MSVC toolchain not tested.
- S0 stays open: no real engine and API versions, CI not green yet.
