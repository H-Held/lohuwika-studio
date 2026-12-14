# 031 - Check results: cursor to report time - Eval

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R2 | positive | GUI test, report 1.1 with trig/targ row time 1.5 ms, click | cursor 1 at 1.5 ms |
| C2 | R2 | positive | max row with time | cursor at that time |
| C3 | R2 | negative | avg row, `time` null, click | cursor unchanged, hover text |
| C4 | R1 | positive | report 1.0 file (014 test data) | 014 behaviour unchanged |
| C5 | R1 | negative | report version 2.0 | STU121 |
| C6 | R1 | positive | real `lohuwika run --report json` of today's dev (`--ignored`) | read, times set |

## Done when

- All checks pass; 014 tests unchanged.
