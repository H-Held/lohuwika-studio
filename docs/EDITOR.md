# Netlist editor

studio#015. Edit the netlist of a case in Studio. Errors come only from
LoHuWiKa; Studio has no SPICE parser.

## Use

- Click a case in "Cases": the editor opens on the right.
- "New case": creates `cases/new-case.cir` (then `new-case-2.cir`, ...) from
  a template with one comment line, an RC circuit and `.tran`, and opens it.
- Line numbers on the left. Colours: comments (`*` line, text after `;`),
  directives (first word with `.`), element letter, values. Display only.
- Undo, Redo: buttons, `Ctrl+Z`, `Ctrl+Y` or `Ctrl+Shift+Z`. Own undo stack,
  one step per change.
- Find: field and "Find next" (or Enter). ASCII case ignored, wraps to the
  start. Status shows `Line <n>` or `not found`.
- "Save case" or `Ctrl+S` writes the file. Not saved: `*` after the name in
  the editor heading and the window title.
- Run saves the case first. A save error stops the run.
- Leaving a modified case saves it first: other case, "Close project",
  another project, closing the window. On a save error the case stays open
  (window: close cancelled).

## Messages from LoHuWiKa

After a run (and a check), the editor reads the standard error of `lohuwika`:

- `<netlist>:<n>: error ...` (location, as `lohuwika run` writes import errors)
- `... line <n> ...`, e.g. `error E1002: .meas x: bad (line 7)`

Line `<n>` gets a red number and background; the number shows the message as
tooltip. The list "Messages from LoHuWiKa" shows the messages; a click on one
with a line selects that line. Failed run: every stderr line is listed. Ended
run: only lines with a line number (warnings). A line beyond the end of the
file, or a location in another file (an `.include`), is listed without link
and marks nothing.

## Check

"Check" runs `lohuwika check <case>` (no simulation), only if `lohuwika --help`
lists a usage line `lohuwika check ...`. LoHuWiKa `dev` (2026-12-14) has no such
command: the button stays hidden. Asked once per engine setting, on a
thread.

## Changed on disk

Every frame the editor compares modification time and size of the file. A
change with other content opens the dialog
`error STU130: <file> changed on disk. Reload or keep your version?`:

- "Reload": takes the file; the editor text before is one undo step.
- "Keep my version": keeps the text, marked `*` until saved. Asked again only
  after the next change.

A removed file is no change; saving writes it again.

## Errors

| Code | Text |
|---|---|
| `STU130` | `<file> changed on disk. Reload or keep your version?` (dialog) |
| `STU131` | `cannot save <file>: <reason>` (text stays in the editor) |
| `STU132` | `cannot read <file>: <reason>` (case not opened) |
| `STU014` | `cannot write '<file>': <reason>` ("New case") |
