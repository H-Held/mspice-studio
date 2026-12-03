# Rules for AI agents working in this repository

Binding for every AI tool. Read before changing anything:

1. [docs/WORKFLOW.md](docs/WORKFLOW.md): branches, locks, progress, merge, tests, decisions
2. [docs/PRODUCT_PLAN.md](docs/PRODUCT_PLAN.md): parts, order, boundaries
3. [tickets/README.md](tickets/README.md), and [tickets/BOARD.md](tickets/BOARD.md) **on `dev`**
4. [docs/TESTING.md](docs/TESTING.md)
5. [README.md](README.md), [docs/PLAN.md](docs/PLAN.md)
6. In the MSpice repository: `AGENTS.md`, `docs/VERSIONING.md`,
   `docs/integration/KICAD_FORK.md`

## Most important rules

Details and exceptions: WORKFLOW.md.

- **Caveman style** for chat **and** files: short, most important first, no
  filler. Never shorten facts, numbers, units, negations. Commands, paths and
  error messages verbatim. Not for legal texts, program output, expected test
  output, quotes, protocol fields. Full sentences for warnings, procedures,
  questions.
- **Lock first, then work.** Lock = `tickets/NNN-slug/LOCK.md` on `dev`. Only
  the holder releases it. Only Henry overrides.
- **Branch** `ticket/NNN-slug` from `dev`, merge back to `dev` yourself with
  `--no-ff`. Ticket fields `Base`, `Branch`, `Merge into` win.
- **`main` and tags:** only Henry, or his AI on his explicit order. Never
  force-push or delete permanent branches (`main`, `dev`).
- **Progress:** `PROGRESS.md` on the ticket branch. Push at least every 30
  minutes of active work. Short `SUMMARY.md` at merge.
- **Cleanup ticket every 5 merged tickets:** review, refactor, clean up code
  and tests, no behaviour change. Whoever merges the 5th ticket creates it from
  `tickets/_template/cleanup/`. Details: WORKFLOW.md, "Cleanup ticket".
- **Assume, record, continue.** Ask Henry only for important decisions, in
  `decisions/open/` on `dev`.
- **Protected files** (this file too): change only with Henry's order or a
  closed decision. List: WORKFLOW.md.
- **No secrets, private data, e-mail addresses or local user paths** in files.

## Every change

- Rust: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked --
  -D warnings`, `cargo test --workspace --release --locked`, `cargo deny check`
  must pass before every commit. No `unsafe` without a comment explaining why it
  is sound.
- Dependencies only under MIT, Apache-2.0, BSD, ISC, Zlib, Unicode or MPL-2.0
  (unmodified); never GPL/LGPL/AGPL. Other licences: one exception per package
  in `deny.toml`, only with Henry's decision.
- Keep logic out of widgets so it can be tested without a window. Positive and
  negative tests for every feature. Never manipulate tests.
- Never duplicate engine or validator logic; call MSpice crates or its API.
- Never link Studio code with KiCad. mspice-eda starts Studio as a separate
  program.
- English, commits `area: summary` (areas: core, app, docs, ci, repo, tickets),
  signed off with `git commit -s`.
- Add an entry with version impact to CHANGELOG.md.
