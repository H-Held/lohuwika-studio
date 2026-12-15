# 029: own CI step for the wall-time redraw test?

- Ticket: studio#029 (merged)
- Asked: 2026-12-15, DennisPockrandt
- Status: closed

## Question

Henry's answer to 029 keeps the wall-time measurement as a separate
`speed_slow` test, "run alone". CI runs it inside the one `cargo test
--workspace --release --locked` step, in parallel with all other tests.
CI passed so far (run 49409944663, all 3 OS). Locally under load it
fails (17.7 to 19.7 ms at load 15 to 18). `.github/` is protected.

## Options

| Option | Consequences |
|---|---|
| A: main step `-- --skip speed_slow`, new step `cargo test --release --locked -p lohuwika-studio --test gui -- speed_slow::waveform_redraw_wall_time --test-threads=1` | runs really alone, about 1.5 s more per job |
| B: no change | runs in parallel; may fail when the runner is busy |

## Recommendation

A.

## Blocked

Nothing.

## Can continue

Everything.

## Answer

Henry, 2026-12-15 (mail to Dennis, answer to the three questions): A.
