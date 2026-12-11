# Changelog

Style: Keep a Changelog. Every entry ends with its version impact: `(X)`, `(Y)`
or `(Z)`. Rules: [docs/WORKFLOW.md](docs/WORKFLOW.md#versions).

## [Unreleased]

### Added

- Shared agent workflow, product plan, ticket and decision system. (Z)
- Rust workspace: empty window with menus and about dialog, state model and
  version check. (Y)
- Projects: start screen with "New project", "Open project" and recent
  projects; fixed project folders and `studio-project.toml` (format 1.0);
  errors `STU010` to `STU014`. (Y)
- Release archives `scripts/package.sh` and `scripts/package.ps1` with
  `dist/SHA256SUMS`, byte-identical per commit; README names the MSpice
  download (studio#016). (Z)

### Fixed

- `Cargo.lock`: serde 1.0.229 (yanked) updated to 1.0.230; `cargo deny`
  passes again (studio#017). (Z)

