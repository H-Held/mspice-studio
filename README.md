# MSpice Studio

Graphical front end for the [MSpice](https://github.com/H-Held/MSpice)
circuit simulator: run simulations, inspect waveforms in an oscilloscope view,
edit and validate library parts, run project tests.

> Status: early. Empty window with menus and about dialog, see
> [crates/](crates/README.md). No engine connection yet. See
> [docs/PLAN.md](docs/PLAN.md).

## Download and MSpice

Studio needs the MSpice simulator: download it from the
[MSpice releases](https://github.com/H-Held/MSpice/releases). Studio finds the
`mspice` program in this order: the setting `mspice_path` (File > Settings),
the environment variable `MSPICE_BIN`, then `PATH`.

Studio archives (`mspice-studio-<version>-<target>.tar.gz` or `.zip`) and
their `SHA256SUMS` come from `scripts/package.sh` (Linux) and
`scripts/package.ps1` (Windows); see the scripts for details.

## Licence

Apache License 2.0 with the Commons Clause condition, like MSpice: use and
modify it freely, also in companies, but do not sell it. Provided without
warranty; the authors accept no liability. See [LICENSE](LICENSE).

## Contributing

Positive and negative tests for every change, English, commits signed off
with `git commit -s`. See [AGENTS.md](AGENTS.md), [workflow](docs/WORKFLOW.md),
[product plan](docs/PRODUCT_PLAN.md), [tickets](tickets/README.md).

Outside contributors: pull request into `dev`. Team members with write access
and their AIs: tickets and direct merge into `dev`. Only Henry updates `main`.
