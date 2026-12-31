# 040: AGENTS.md "All tests" command: point to scripts/full-test.sh?

- Ticket: studio#040
- Asked: 2026-12-26, dennisclaude1
- Status: closed

## Question

`AGENTS.md` (protected) says "All tests: `cargo test --workspace --release
--locked`". That command runs the wall-time redraw test next to all other
tests, and under load it fails although the code is fine. studio#040 adds
`scripts/full-test.sh`, which runs it alone as CI does. May `AGENTS.md` name
`scripts/full-test.sh` (see `docs/TESTING.md`, "Full run") as the command for
all tests instead?

## Why it matters

Agents read `AGENTS.md` first. With the old command their full runs stay red
under load and they rerun the test by hand (studio#021, 006).

## Options

| Option | Consequences |
|---|---|
| A: `AGENTS.md` "All tests: `scripts/full-test.sh` (docs/TESTING.md, Full run)" | same verdict as CI everywhere; one protected line changes |
| B: no change | `docs/TESTING.md` has the script; agents who only read `AGENTS.md` still get red full runs under load |

## Recommendation

A.

## Blocked

Nothing. studio#040 merged with the script and `docs/TESTING.md`.

## Can continue

Everything.

## Answer

Henry, 2026-12-30 (chat with his AI): A.

Checked on 2026-12-30: `scripts/full-test.sh` runs through under Git Bash on Windows (602 passed, 0 failed).
