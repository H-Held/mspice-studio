# Rules for AI agents working in this repository

Read this file, [README.md](README.md), [docs/PLAN.md](docs/PLAN.md) and, in
the MSpice repository, `AGENTS.md`, `docs/VERSIONING.md` and
`docs/integration/KICAD_FORK.md`.

- Branches: `main` (stable, maintainers only), `dev` (integration through pull
  requests), `stage/<S-number>-<slug>`. No direct pushes to `main`/`dev`, no
  force-push on shared branches.
- Rust: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test --workspace`, `cargo deny check` must pass before every commit.
  No `unsafe` without a comment explaining why it is sound.
- Dependencies only under MIT, Apache-2.0, BSD, ISC, Zlib, Unicode or MPL-2.0
  (unmodified); never GPL/LGPL/AGPL.
- Keep logic out of widgets so it can be tested without a window. Positive and
  negative tests for every feature.
- Never duplicate engine or validator logic; call MSpice crates or its API.
- English, commits `area: summary`, signed off with `git commit -s`.
- Keep `handoff/<topic>.md` (not committed) current after every finished step.
