# 016 - Release archives of Studio with checksums - Eval

## Setup

Clean checkout on Linux and Windows.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | run both scripts | archives with listed files |
| C2 | R1 | negative | dirty tree | exit 1, `package: working tree not clean`, `dist/` unchanged |
| C3 | R2 | positive | `sha256sum -c dist/SHA256SUMS` | `OK` |
| C4 | R2 | negative | one byte changed | `FAILED` |
| C5 | R3 | positive | package twice | byte-identical |
| C6 | R3 | negative | package after an extra commit | archive differs |
| C7 | R4 | positive | README link check | LoHuWiKa download link valid |
| C8 | R4 | negative | temp copy with broken link | check fails |

## Required tests

- `all`

## Done when

- All checks pass.
