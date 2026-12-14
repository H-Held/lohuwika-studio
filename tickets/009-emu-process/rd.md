# 009 - Start lohuwika-emu with a run, firmware co-simulation from Studio

- Status: blocked
- Difficulty: hard (two child processes, ports, crash and hang handling, no leftovers)
- Task: S6 (part)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/009-emu-process
- Merge into: dev
- Needs: studio#004 (runner on `dev`); studio#007 (compat check on `dev`); LoHuWiKa#057 (`--cosim` on LoHuWiKa `dev`)
- Related: studio#010, studio#011, emu#010 (error `bye`)
- Decision: none
- Version impact: Y

## Goal

Product acceptance: Studio starts LoHuWiKa and emu. A case with firmware runs
with one click; every failure shows the exact error, nothing hangs, no
process is left.

## Requirements

- R1: Case setting "firmware": ELF path and emu target (list read from
  `lohuwika-emu list-targets`; Studio has no target list of its own).
- R2: Run: Studio picks a free local TCP port, starts `lohuwika-emu --target <t> --firmware <elf> --listen tcp:127.0.0.1:<port>` (exact option form as in `lohuwika-emu --help`), waits for "listening" (≤ 5 s), writes the cosim TOML of
  LoHuWiKa#057 next to the result, starts `lohuwika run --cosim ... --events ...`.
- R3: Stop and run end: both processes end; emu gets `bye` from LoHuWiKa;
  after 2 s Studio kills what is left.
- R4: Without firmware setting: run as before, emu not started.

## Edge cases and errors

- emu not found: `STU080: lohuwika-emu not found. Firmware simulation is not available; circuit simulation still works.` Run not started.
- emu protocol incompatible (studio#007): `STU081: lohuwika-emu <found> uses protocol <p>; this Studio needs <q>.x.` Run not started.
- emu does not listen within 5 s: `STU082: lohuwika-emu did not start within 5 s: <first stderr line>`, emu killed.
- emu crashes during run: LoHuWiKa reports E1022 or E1023; Studio shows `STU083: firmware simulation stopped: <LoHuWiKa error line>`, result kept up to stop time, marked partial.
- emu hangs: LoHuWiKa reply timeout (E1022) → same as crash, emu killed.
- `list-targets` fails: `STU084: cannot read targets: <first stderr line>`.

## Affected areas

- `crates/studio-core/` (emu runner, cosim file), `crates/studio-app/` (case settings, messages), tests with fake emu program, `CHANGELOG.md`.

## Out of scope

- Pin/UART display (studio#010). Several endpoints in one case (later).

## Decisions and assumptions

- 2026-12-09: TCP on 127.0.0.1 on all systems (Windows has no Unix sockets in the protocol) (assumed).
- 2026-12-09: Error codes STU080–STU089 (assumed).
