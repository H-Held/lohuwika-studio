# 013 - Screenshots, README pictures and social preview images - Eval

## Setup

`cargo build --release --locked`, LoHuWiKa `dev` build for the example run.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | run script | 3 PNG files, each 1600 × 1000 |
| C2 | R2 | positive | run script twice | files byte-identical (or pixel diff 0) |
| C3 | R3 | positive | README link check | all images found, each has alt text |
| C4 | R4 | positive | `file docs/img/social-preview.png` | 1280 × 640 |
| C5 | R5 | negative | size check | every PNG ≤ 500 KB; check fails on a 600 KB test file |
| C6 | R1 | negative | run without example result | exit not 0, message `screenshot: run the buck example first (...)` |
| C7 | R2 | negative | temp change of window size | pictures differ, determinism check fails |
| C8 | R3 | negative | broken image link in temp copy | link check fails |
| C9 | R4 | negative | social image 1280 × 600 in temp copy | size check fails |
| C10 | R5 | positive | size check | all PNG ≤ 500 KB |

## Required tests

- `all`

## Done when

- All checks pass.
