# 032 - CI job with the real engine and check for silent skips - Eval

## Setup

Branch with Actions enabled.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | push branch, job runs | 5 ignored tests run (count 5 in log) and pass |
| C2 | R1 | negative | temp branch: wrong engine repo path | job fails, no test step green |
| C3 | R2 | positive | Linux test job as runner user | passes, no skip line |
| C4 | R2 | negative | temp branch: step as root (`sudo -E`) | fails with `silent skip in CI: ` |
| C5 | R3 | positive | `docs/TESTING.md` | section present |
| C6 | R3 | negative | link check with broken link in temp copy | fails |

## Required tests

- All fast tests.

## Done when

- All checks pass, link to green run in `SUMMARY.md`.
