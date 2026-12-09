# 010 - Pin and UART view - Eval

## Setup

`cargo build --release --locked`. Events test files in `crates/studio-core/tests/data/events/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | kittest with events of 20 edges | one digital row, 20 edges at the file times |
| C2 | R2 | positive | UART bytes `tick 0\r\n` | console line `tick 0` with time of `t` byte |
| C3 | R2 | positive | byte 0x07 | shown as `\x07`; hex view shows `07` |
| C4 | R3 | positive | click line | cursor time equals line time |
| C5 | R4 | positive | pin names | row label `GPIO2 (led_a)` style from config |
| C6 | R1 | negative | events file removed | `STU090` exact text, analog curves shown |
| C7 | - | negative | line 7 not JSON | `STU091: events ... line 7: ...`, lines 1–6 shown |
| C8 | R2 | negative | invalid UTF-8 byte 0xFF | shown `\xFF`, no panic |
| C9 | R3 | negative | click on console header | cursor unchanged |
| C10 | R4 | negative | event pin not in config | label pin name plus `(no net)` |

## Required tests

- `all`

## Done when

- All checks pass.
