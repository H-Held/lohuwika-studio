# 022 - Live Monte Carlo and layout view - Eval

## Setup

Commands from `docs/TESTING.md`; a fake stream server in the tests replays
recorded JSON lines.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | replay 200 `mc_run` + `mc_stats` | histogram counts equal the last `mc_stats`; yield shown |
| C2 | R1 | negative | stream with `live_version` 2 | `STU221` `live stream version 2 not supported (need 1)`, nothing shown |
| C3 | R2 | positive | click worst run | waveform view opens for that run (fake runner records seed) |
| C4 | R2 | negative | stream with 0 runs and final stats | panel shows `no runs`, no crash |
| C5 | R3 (moved to 041) | positive | replay `layout` lines | table updated, changed items highlighted |
| C6 | R3 (moved to 041) | negative | `layout` line for an unknown check | row added with the check name, no crash |
| C7 | R4 | positive | 1000 lines in 1 s | frame time < 50 ms (GUI test measures) |
| C8 | R4 | negative | test helper: render on every line | test detects > 10 updates per second and fails |
| C9 | R5 | positive | lines rev 3 then rev 2 | rev 2 ignored |
| C10 | R5 | negative | lines rev 2 then rev 3 | rev 3 shown |
| C11 | - | negative | server closes the stream | `STU220` `live stream ended: ...`, last state visible |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).
