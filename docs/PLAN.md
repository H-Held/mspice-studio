# MSpice Studio plan

MSpice Studio is the standalone graphical front end of
[MSpice](https://github.com/H-Held/MSpice): set up and run simulations, look
at waveforms, edit and validate library parts, run project tests. It works
without KiCad. Inside the KiCad-based editor, the same views are reused (see
MSpice `docs/integration/KICAD_FORK.md`).

## Decisions (proposals, to be confirmed)

| Topic | Proposal | Reason |
|---|---|---|
| Language | Rust | same language as the engine after the migration; one toolchain |
| GUI toolkit | `egui` (MIT/Apache-2.0) with `egui_plot`, rendering through `wgpu` | immediate mode, fast, cross-platform, permissive licence; custom `wgpu` waveform renderer if `egui_plot` is too slow for long runs |
| Avoid | Qt (LGPL handling), Slint (GPL or commercial), Electron (size, speed) | licence or speed |
| Engine link | MSpice as a Cargo dependency (library crate) for local runs; JSON-RPC client for remote or long runs | no subprocess needed for simple use |
| Platforms | Windows, Linux, macOS | |

## Features by stage

| Stage | Content | Acceptance |
|---|---|---|
| S0 | Repository, CI (fmt, clippy, test on Windows/Linux/macOS), empty window with menu, about box showing engine and API version | CI green |
| S1 | Open a SPICE netlist or project sidecar file, run, progress bar, stop | Same results as `mspice run` (compared in a test) |
| S2 | Oscilloscope view: channels, time base, trigger, cursors, measurements, math, FFT, min/max decimation | 10 million points per channel pan and zoom at 60 fps on a mid-range PC |
| S3 | Library browser and part editor: form generated from the part schema, live validation with libcheck codes and hints, preview of curves, merge libraries | Every libcheck error code can be produced and is shown at the right field |
| S4 | Device and stimulus editor: off-board devices on connectors, stimulus modes (constant, steps, ramp, curve, sine, profile, random), sweeps and Monte Carlo setup | Round trip: edit, save sidecar, reload gives identical file |
| S5 | Test runner: project `[[tests]]`, results with links to the failing time in the scope | Matches `mspice test` output |
| S6 | Firmware in the loop: choose firmware per MCU, start mspice-emu endpoint, show UART console and pin events next to waveforms | Example ESP32 project runs end to end |
| S7 | Optional AI chat panel with selectable providers (same tool set as the MCP server in mspice-kicad); watch mode for AI actions inside Studio (narration, step mode, undo), as in MSpice INT-13 | Works with no provider configured; key stored in the OS credential store; AI steps can be stopped and undone |

## Origin of requirements

Display parts of tasks whose computation lives in MSpice: limit violations
and traffic light (earlier V30a/V30b, MSpice ENG-15/ENG-16), parasitics
switch per net (V28, V40; MSpice INT-03, INT-07), progress and sweeps (V23;
MSpice ENG-18), test runner (MSpice INT-09).

## Versions

Follows MSpice `docs/VERSIONING.md`: SemVer releases, the README lists which
MSpice versions and API versions each Studio release supports. Studio refuses
a library format or API with an unknown MAJOR version with a clear message.

## Tests

Positive and negative tests for every feature; GUI logic is kept out of
widgets so it can be tested without a window; screenshot tests for the scope
view against reference images with a pixel tolerance.
