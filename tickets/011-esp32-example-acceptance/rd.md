# 011 - ESP32 example in Studio and product acceptance test

- Status: blocked
- Difficulty: medium (example menu, end-to-end test against CLI)
- Task: product acceptance (PRODUCT_PLAN.md)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/011-esp32-acceptance
- Merge into: dev
- Needs: studio#010 (pin and UART view on `dev`); LoHuWiKa#058 (example files on LoHuWiKa `dev`)
- Related: emu#020, emu#018 (package with ELF), studio#013
- Decision: none
- Version impact: Y

## Goal

Exactly the acceptance of `docs/PRODUCT_PLAN.md`: Studio opens the ESP32
example and starts LoHuWiKa and emu. Waveforms, pins and UART are visible.
Values match a CLI run. Every failure case shows the exact error.

## Requirements

- R1: Menu Help → Examples lists the examples shipped with LoHuWiKa (folder
  `examples/` next to the `lohuwika` program or in the LoHuWiKa package);
  "ESP32-S3 demo" opens it as a new project copy in a user folder (original never changed).
- R2: Firmware path of the copy points to `esp32s3-demo.elf` of the emu package.
- R3: One click "Run": result shows LED net curve, GPIO2/GPIO4 rows, UART lines `tick n`.
- R4: Acceptance test (`speed_slow`, Linux CI job with emulators): Studio
  path result equals `lohuwika run` CLI result of LoHuWiKa#058 (CSV byte-identical
  for same inputs).
- R5: Negative acceptance cases each tested: emu missing (STU080), wrong
  protocol (STU081), emu crash (STU083), emu no answer (STU083 via E1022).
  Each: exact text, GUI responsive, no process left after 3 s.

## Edge cases and errors

- Examples folder not found: `STU100: examples not found next to lohuwika (<path>)`, menu entry disabled.
- emu package without ELF: `STU101: example firmware <file> not found; install lohuwika-emu with examples`.

## Affected areas

- `crates/studio-app/` (examples menu), `crates/studio-core/` (copy project), acceptance tests, `CHANGELOG.md`.

## Out of scope

- New example content (LoHuWiKa#058, emu#020).

## Decisions and assumptions

- 2026-12-09: Examples are copied before opening so users can edit them (assumed). Error codes STU100–STU109.
