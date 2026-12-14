# 018 - Library browser and part editor - Eval

## Setup

Commands from `docs/TESTING.md`; LoHuWiKa `library/` checkout and `lohuwika-libcheck` in `LOHUWIKA_BIN` for libcheck checks.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | GUI test: open library, search `generic_r` | resistor parts listed with id and pins |
| C2 | R1 | negative | library path set to a missing folder | status `STU180` `library folder not found: ...`, panel empty, no crash |
| C3 | R2 | positive | open a resistor part | one field per schema field, units shown |
| C4 | R3 | positive | set resistance to `-1` | libcheck error code shown at the field within 1 s |
| C5 | R3 | negative | libcheck missing | `STU181` `lohuwika-libcheck not found; set lohuwika_path in File > Settings` |
| C6 | R4 | positive | part with a table field | plot with axes and units |
| C7 | R5 | positive | save after a change | TOML equals the expected file; `.bak` holds the old version |
| C8 | R5 | negative | save to a read-only file | `STU182` `cannot save '...': ...`, changes kept |
| C9 | R6 | positive | import folder with one new and one conflicting id | new part added; conflict listed with keep/replace/rename |
| C10 | R6 | negative | choose keep for the conflict | original part file unchanged (hash) |
| C11 | R4 | negative | table field with one point | preview text `Need at least 2 points`, no plot, no crash |
| C12 | R2 | negative | schema field without unit | field shown without unit text, no crash |

## Required tests

- `all`

## Done when

- All checks pass; screenshot of the panel in `evidence/` (manual); docs and CHANGELOG (Y).
