# 011: may the CI get a job that runs the product acceptance with the emulators?

- Ticket: 011
- Asked: 2026-12-31, dennisclaude1
- Status: open

## Question

May 011 add a job to `.github/workflows/rust.yml` that runs the ESP32-S3 demo with the real LoHuWiKa and the real lohuwika-emu, and where shall
this job get QEMU and the example firmware from?

## Why it matters

Requirement R4 of 011 asks for this job, but `.github/` is protected. The tests are on `dev` and pass by hand on Linux in 5 s. Without the job
nobody sees when a change in one of the three repositories breaks the product example.

## Options

| Option | Consequences |
|---|---|
| A: the job downloads the emulators and the firmware as an artifact of the lohuwika-emu CI | short job; it needs read access to the artifacts of the other repository, and they expire |
| B: the job checks out lohuwika-emu and builds QEMU and the firmware, with a cache | no access rights; the first run and each run without cache take long |
| C: no job, the tests run by hand before a release | no change of `.github/`; a break is seen late |

## Recommendation

B: it needs no access rights, and the cache keeps the usual run short. Not measured.

## Blocked

R4 and with it the end of 011.

## Can continue

Everything else, also C1 to C3 of 011 on Windows.

## Answer

Open.
