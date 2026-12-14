# Library browser and part editor

Studio#018. Browse a part library, edit part parameters, see
`lohuwika-libcheck` findings while typing, import parts from another folder.
Studio holds no format rules: every check comes from `lohuwika-libcheck`.

## Use

- Menu bar **Library**: shows or hides the panel (left) and its status bar
  (bottom).
- **Library folder**: the LoHuWiKa `library/` folder or a project library.
  Default: `library/` of the LoHuWiKa installation, found next to the
  `lohuwika_path` setting (File > Settings), next to `LOHUWIKA_BIN` or the
  `lohuwika` / `lohuwika-libcheck` program in `PATH` (release archive:
  next to the program; source checkout: two levels above `target/release`).
  **Project library**: `<project>/libraries`.
- With `library.toml`, its `parts` patterns decide the part files; without,
  every `.toml` file below the folder with a `[part]` table.
- Tree by `category` (`passive/resistor`). Each part: id, then
  `<category> | pins: <pins> | <licence>`.
- **Search**: id, `compatible`, description; case is ignored.
- Click a part: editor window. One field per `[[parameters]]` entry: the
  value is its `default`, with unit, allowed range (`min`, `max`) and help
  text (`description`). Choices and booleans: drop-down.
- Live check: 300 ms after the last change Studio writes a copy of the part
  (and its curve CSV files) to a temporary folder and runs
  `lohuwika-libcheck check --format=json <copy>`. Each finding shows at the
  field whose `[[parameters]]` table holds its line; other findings under
  "Other findings" with their line.
- Curves (`[[curves]]`, CSV): plot with value range; axis titles
  `x: <column> [<unit>]`. Fewer than 2 points: `Need at least 2 points`.
- **Save**: writes only the changed values, layout, comments and field order
  stay as in the file. The previous file goes to `<file>.bak`. Save and Close
  sit at the top of the editor, so check results never move them
  (studio#027).
- **Import parts**: choose a folder. New ids are copied (same relative path,
  with their curve files). Same id: choose **Keep** (default, nothing
  changes), **Replace** (old file to `.bak`) or **Rename** (new id, file
  `<new id>.toml`). All new ids are checked before anything is written.

## `lohuwika-libcheck`

Looked for next to the `lohuwika_path` setting (program or folder, File >
Settings, studio#004, studio#025), then next to `LOHUWIKA_BIN`, then in
`PATH`. After Save in File > Settings the next opened part uses the new path. The LoHuWiKa release archive does not contain `lohuwika-libcheck` yet;
build it with `cargo build --release -p lohuwika-libcheck` in LoHuWiKa and put it
next to `lohuwika`.

## Errors

| Code | Text |
|---|---|
| `STU180` | `library folder not found: <path>` (status bar, panel empty) |
| `STU181` | `lohuwika-libcheck not found; set lohuwika_path in File > Settings` |
| `STU182` | `cannot save '<file>': <reason>` (edits stay) |
| `STU183` | `lohuwika-libcheck failed: <reason>` (exit code other than 0 or 1, unreadable report) |
| `STU184` | `cannot read part '<file>': <reason>` |
| `STU185` | `invalid part id '<id>': use a lowercase letter, then lowercase letters, digits or '_'` |
| `STU186` | `part id '<id>' is already in the library` |
| `STU187` | `cannot import '<path>': <reason>` |
| `STU188` | `cannot read curve '<file>': <reason>` |
