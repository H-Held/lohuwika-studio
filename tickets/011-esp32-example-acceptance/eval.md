# 011 - ESP32 example in Studio and product acceptance test - Eval

## Setup

Linux with LoHuWiKa, emu (incl. QEMU) and Studio `dev` builds; `LOHUWIKA_BIN`, emu path set. Fakes from studio#009 for C6–C9.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | kittest: Help → Examples → "ESP32-S3 demo" | project copy in user folder, original files unchanged (hash) |
| C2 | R2 | positive | settings of the copy | firmware path ends `esp32s3-demo.elf`, file exists |
| C3 | R3 | positive | Run (real, `speed_slow`) | LED curve, 2 pin rows, ≥ 1 `tick` line visible |
| C4 | R4 | positive | compare Studio result with CLI | byte-identical CSV |
| C5 | R4 | negative | change one sample in a temp copy of the CLI CSV | compare step fails |
| C6 | R5 | negative | emu missing | `STU080` text, UI responsive (frame < 100 ms), no process after 3 s |
| C7 | R5 | negative | fake emu wrong protocol | `STU081`, same conditions |
| C8 | R5 | negative | fake emu crash | `STU083`, same conditions |
| C9 | R5 | negative | fake emu hangs | `STU083` with E1022, same conditions |
| C10 | R1 | negative | examples folder removed | `STU100` text, menu entry disabled |
| C11 | R2 | negative | ELF removed | `STU101` text, run not started |
| C12 | R3 | negative | firmware `blink` ELF (no UART) | console text `no UART data`, curves and pin rows shown |
| C13 | R5 | positive | after each negative case: normal run | `Finished` without Studio restart |

## Required tests

- `all`; acceptance in `speed_slow`.

## Done when

- All checks pass on Linux CI; Windows manual run of C1–C3 recorded in `results.md`.
