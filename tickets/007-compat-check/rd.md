# 007 - Version compatibility check with LoHuWiKa and lohuwika-emu

- Status: in-progress
- Difficulty: hard (two external programs, version rules from VERSIONING.md, many error cases)
- Task: S0 (part: about box shows real engine and API version)
- Requested by: Henry
- Locked by: dennisclaude1 (Claude Code)
- Base: dev
- Branch: ticket/007-compat-check
- Merge into: dev
- Needs: none (done: LoHuWiKa#020 `lohuwika --version --json`, `check_compat`; emu#003 `--version --json`; studio#004 program location logic of the runner)
- Related: studio#005, studio#006
- Decision: none
- Version impact: Y

## Goal

At start and whenever Studio connects to LoHuWiKa or lohuwika-emu, it compares the
versions with what this Studio supports. If they do not fit, the user gets a
clear, human-readable message: what is wrong, which versions, what to do. No
silent failure, no raw code only.

## Requirements

- R1: `studio-core`: one `Compat` table: supported engine API `MAJOR.MINOR`
  (now `0.1`), supported emu protocol range (now `0` to `0`).
  - Engine: same rule as `check_compat` of LoHuWiKa#020. Same MAJOR and equal or
    newer MINOR accepted. At MAJOR 0 the MINOR must be equal. Read as
    `MAJOR.MINOR` with the existing parser (`STU001`).
  - Emu: protocol versions are whole numbers, `protocol` has `min` and `max`.
    Accepted when both ranges share a version.
- R2: `probe_engine()` and `probe_emu()` start the program with its version
  option as separate process, time limit 5 s, and read versions from the
  output defined by LoHuWiKa#020 and emu#003. Studio invents no version
  value.
- R3: Check runs at app start (engine; emu only if configured or found) and
  again before each run and each emu connection. States per program:
  `Compatible`, `Incompatible`, `NotFound`, `Unknown`.
- R4: Incompatible: dialog and status-bar badge with this GUI text: `LoHuWiKa
  engine <found> is not compatible with this LoHuWiKa Studio. Studio supports
  engine API <supported>. Please install a matching LoHuWiKa or update LoHuWiKa
  Studio.` Same for emu with "lohuwika-emu" and "protocol". Run and connect
  buttons are disabled while `Incompatible`. "Details" shows found and
  supported versions. `<supported>` is `0.<MINOR>` at MAJOR 0, else
  `<MAJOR>.x`; for the protocol `<min>` or `<min>..<max>`.
- R5: `NotFound`: `LoHuWiKa engine not found. Set its path in Settings.` For emu:
  `lohuwika-emu not found. Firmware simulation is not available; circuit
  simulation still works.` Studio works without emu.
- R6: `Unknown` (program runs but output cannot be read, or time limit): message
  names the program, the exit code or `timed out after 5 s`, and the raw first
  output line. Run stays disabled for the engine.
- R7: About box shows the real versions: `LoHuWiKa engine: <version> (API
  <api>)` or `LoHuWiKa engine: not connected` when `NotFound`. Same for emu line.
  This replaces the fixed line of studio#001.
- R8: Messages are plain English sentences. The code is appended in brackets.

## Edge cases and errors

- `STU060` incompatible engine, `STU061` incompatible emu, `STU062` not found,
  `STU063` unknown output. Full user text as in R4 to R6, then ` (STU06x)`.
- Output with extra fields: ignored. Missing API field: `Unknown`.
- Engine MAJOR (at MAJOR 0: MINOR) newer than supported: text advises "update LoHuWiKa Studio";
  older: "update LoHuWiKa".
- Probe output with sign, spaces, leading zeros: `Unknown` with `STU001`
  reason.
- Both programs missing: Studio starts, about box shows two "not connected"
  lines, no crash.

## Affected areas

- `crates/studio-core/`: `compat.rs`, `probe.rs`, `about.rs`, `error.rs`,
  tests. Existing `tests/about.rs` (fixed engine line) changes by design, see
  decisions.
- `crates/studio-app/`: start check, dialog, badge, about box.
- `docs/TEST_CHANGES.md` (new row), `README.md` (supported versions),
  `CHANGELOG.md`.

## Out of scope

- Version output in LoHuWiKa or emu (their tickets).
- Auto update, download of engine.
- Library format versions of single files (the engine checks them).

## Decisions and assumptions

- 2026-12-03: `tests/about.rs` expects exactly "LoHuWiKa engine: not connected".
  That stays true for state `NotFound`. Add a `TEST_CHANGES.md` row before
  changing the test; the old expectation stays as the `NotFound` case, so
  nothing is weakened.
- 2026-12-03: probe time limit 5 s (assumed).
- 2026-12-21: R1, R4 follow the real values: engine API is `0.1`, emu protocol is
  a range of whole numbers. The old text assumed API 1.x and a protocol MAJOR.
