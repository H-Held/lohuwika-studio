# Device and stimulus editor

Studio#020. Panel "Stimuli": the devices on the board's connectors, their
stimuli with a preview, and the sweep and Monte Carlo setup of the project.

**Interface: LoHuWiKa spec.** The project file format 1.0 (`[[devices]]`,
`stimulus`, `[[sweep]]`, `[tolerance]`) and `lohuwika check-project` are
defined by LoHuWiKa, not here:
[docs/api/project.md](https://github.com/H-Held/lohuwika/blob/dev/docs/api/project.md)
(LoHuWiKa#335). Stimulus modes: `.stim` of LoHuWiKa#012
([library.md](https://github.com/H-Held/lohuwika/blob/dev/docs/api/library.md#driving-quantities)).
Code: `crates/studio-core/src/stimuli/`, panel
`crates/studio-app/src/stimuli_panel.rs`.

## File

- The only `*.lohuwika.toml` in the project folder, as for the
  [tests](TEST_RUNNER.md). None: `STU207`, nothing to edit.
- Edits change only their keys in the TOML document. Comments, order,
  `[[tests]]`, `[report]` and unknown keys stay byte for byte. Open and save
  without a change gives the same bytes.
- A TOML syntax error: `STU200 cannot read '<file>': <line>:<col>: <reason>`.
  The editor is read-only then. An unreadable file: `STU201`.
- Save writes the previous version to `<file>.bak`. When the file changed on
  disk since it was read: `STU205`, nothing written; "Reload" reads it again
  (unsaved edits are lost). Other save errors: `STU204`.
- `devices` or `sweep` in another form than `[[...]]` tables: shown as no
  entries, adding is refused with `STU206`. LoHuWiKa reports the form (E1501).
- `[tolerance]` items in another form than `items = [ {...}, ... ]`, an
  array of inline tables (for example `[[tolerance.items]]`, `items = {...}`
  or an entry that is no inline table): every tolerance change is refused with
  `STU206` at `tolerance.items`, and nothing is written, also not `n`, `seed`
  or `wc`. `tolerance` itself no table: `STU206` at `tolerance`.

## Check

Every change is checked by `lohuwika check-project <copy> --library <dir>...
--json`, 300 ms after the last change, in the background.

- `<copy>` is `.studio-check-<process>-<n>.lohuwika.toml` next to the project
  file, so the netlist, the KiCad netlist and stimulus files resolve as for
  the file itself. It is removed after the check, also when the check ends
  without an answer (studio#051). Studio itself skips these
  files when it looks for the project file; `lohuwika` commands on the
  project folder see a second project file while a check runs.
- Libraries: the LoHuWiKa `library/` next to the programs, and the project
  folder `libraries/` when it has a `library.toml`.
- Each problem goes to the field of its `key` (`devices[2].stimulus.dim`) in
  red, as `<code>: <message>`.
- **Save** is enabled only when the check of the current text is done and no
  problem is in `devices`, `sweep` or `tolerance`. Unknown keys (E1500) and
  problems elsewhere (`[[tests]]`, the netlist) are listed under "Other
  problems in the project file" and do not block saving.
- `lohuwika` not found: `STU030`. An engine without `check-project`, or
  another failure: `STU202` with the error line. A check that ends without
  an answer (an internal failure): `STU202` `check stopped unexpectedly` at
  once, for the text it checked (studio#051). A `project_check_version`
  other than 1.x: `STU203`. Saving waits until a check works.

## Panel

- Menu bar button "Stimuli" opens the panel (left). Opening reads the file
  again.
- One section per device, `<name> (<part>)`: fields name, part, one per pin
  (`J1.1` or `net:<name>`), one per parameter, a box per feature, "Remove
  device" (asks first; Cancel keeps it).
- "Add device": name and part id; the pins of the part come from the library
  with empty nodes to fill in.
- Stimulus per drive: mode list (constant, steps, ramp, curve (table), sine,
  profile, random (seeded)) and one field per argument; "Add stimulus" with
  the drive name (first free drive of the part), "Remove stimulus". Text that
  is no mode stays editable as one line. A drive that has a stimulus: "Add
  stimulus" is disabled with the note `Drive '<drive>' already has a
  stimulus; edit or remove it above`.
- Stimulus arguments are written by position. An empty field before a filled
  one (ramp "to" cleared, random "mean" cleared) is not written, so no value
  moves into another field. The note `Fill '<field>' to write the stimulus;
  the file keeps '<text>'` shows until it is filled; the file keeps the old
  text. Empty fields at the end are left out at once.
- A text field with focus shows what was typed, the document gets the
  value at once. So a space typed at the end of the sweep "values" line stays
  until the next value is typed. Without focus a field shows the document.
- Interference sources (LoHuWiKa#104) are no stimulus mode of format 1.0. They
  are SPICE sources of `library/spice/interference.lib`, set in the netlist.
- Sweep: list, linear (`step`), per decade, per octave; fields as in the
  format. List values are one line, separated by spaces; a value with a
  space, a quote or no text is shown in quotes as a TOML string (`"1 k"`)
  and stays one value (studio#050). A value with a line break, a tab or
  another control character is quoted too, with TOML escapes (`\n`, `\t`,
  `\r`, `\uXXXX`), so it reads back the same (studio#056). A quote without
  its end takes the rest of the line. Monte Carlo: runs (`n`), seed, worst
  case, items (element, type or param, percent, dist).
- Numbers and `true`/`false` are written as TOML values; other text as a
  string (`"2 m"`, `"1k"`, `"{x}"`).

## Preview

A drawing of the stimulus over time, with its value range and end time. Not
the engine's result. The text under it is `<low> .. <high> | <t0> .. <t1> s`:
the value range and the drawn time range. `<t0>` is the first drawn time, for
example 1 s for `steps 1:5 2:6` without a drive `default` (studio#052).

- constant: 1 s. steps: values hold, the drive's `default` before the first
  time, end at 1.25 times the last time. ramp: end at 1.25 times its end.
  sine: 3 periods. Nothing before 0 s.
- curve (table) and profile: the points of the measurement file (`time[s]` or
  `time[ms]`, values in the file's unit, no conversion). Profiles from
  `profiles/<name>.csv` of the libraries.
- random: mean and mean ± sigma. The series itself comes from the engine.
- No numbers (expressions, typos) or a bad range: a note instead.
