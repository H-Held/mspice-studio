# 016 - Progress

- 2026-12-11: `scripts/package.sh`, `scripts/package.ps1` from MSpice#077
  (same rules: clean tree, version tag check, commit time stamps, sorted
  entries, `dist/SHA256SUMS` line replaced). Archive: `mspice-studio` binary,
  `LICENSE`, `THIRD_PARTY.md`, `README.md`, `CHANGELOG.md` (no `NOTICE` in
  Studio). Test binary via `MSPICE_STUDIO_PACKAGE_BINARY`.
- Tests `crates/studio-app/tests/package.rs` (9): C1 to C8 plus missing file
  and tag check. Real run on the repository: `sha256sum -c` OK, five files,
  no home path in the binary.
- README: section "Download and MSpice" (R4). `.gitignore`: `/dist/`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | MSpice link = `https://github.com/H-Held/MSpice/releases` | valid now; the website download page needs Pages (Henry switches it on) |
| 2026-12-11 | C7 checks the link text offline, not over the network | tests run without network; the URL is fixed in the test |
| 2026-12-11 | archive check compares the binary bytes instead of running it | Studio has no `--version`; it opens a window |
| 2026-12-11 | README names `mspice_path` (File > Settings) from studio#004 | merge 016 after 004, so the README is right on `dev` |
| 2026-12-11 | `package.sh` refuses non-Linux systems (`only Linux x86_64 is supported`); packaging tests run on Linux and Windows, macOS checks the refusal | CI macOS 15 (arm64) failed with `only x86_64 is supported`; R1 names Linux and Windows only |
