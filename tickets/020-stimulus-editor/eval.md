# 020 - Device and stimulus editor - Eval

## Setup

Commands from `docs/TESTING.md`; example sidecar files in the test data.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | open example sidecar | all devices listed |
| C2 | R2 | positive | add sine 1 kHz 1 V | preview shows 1 kHz, 1 V peak ±1 % |
| C3 | R2 | negative | ramp duration −1 | field error, save disabled |
| C4 | R3 | positive | sweep R1 1k..10k, 10 steps | sidecar entry equals expected text |
| C5 | R4 | positive | open, save, reload without change | file byte-identical |
| C6 | R4 | negative | sidecar with unknown key `foo = 1`, edit another field, save | `foo = 1` still present |
| C7 | - | negative | sidecar with syntax error | `STU200` `cannot read '...': ...:...: ...`, editor read-only |
| C8 | R1 | negative | remove a device, cancel the dialog | device still listed, file unchanged |
| C9 | R3 | negative | sweep with 0 steps | field error, save disabled |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).
