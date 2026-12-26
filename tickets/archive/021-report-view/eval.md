# 021 - Report view - Eval

## Setup

Commands from `docs/TESTING.md`; `LOHUWIKA_BIN` with LoHuWiKa#096 for engine checks; fake runner for the rest.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | open panel on a project with results | checklist equals `--list-checks` output |
| C2 | R2 | positive | deselect two checks | project file `[report] exclude` holds both names |
| C3 | R3 | positive | Export PDF | file exists, status shows path, exit 0 of the run |
| C4 | R3 | negative | project without results | `Run the project first`, export disabled |
| C5 | R4 | positive | auto-regenerate on, change a netlist limit and rerun | status shows a new `report: regenerated ...` line |
| C6 | R4 | negative | auto-regenerate off | watch process ended within 2 s (no orphan) |
| C7 | - | negative | fake lohuwika without `report` | `STU210` `lohuwika ... has no report command; need LoHuWiKa with ticket 096` |
| C8 | R2 | negative | select all again | `exclude` entry removed from the project file, other keys unchanged |
| C9 | R1 | negative | fake `--list-checks` returns exit 1 | panel message with the error text, checklist empty |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).
