# 036 - Summary

## Result

A message about an included file with a Windows drive letter no longer marks
a line of the case (R1). A location of the case itself with a drive letter
still gives its line (R2). Unix messages are unchanged (R3).

`crates/studio-core/src/engine_messages.rs`:
- `has_location` replaces `split_once(':')`. It skips a leading drive
  (`X:\` or `X:/`, `drive_len`) before it looks for `:<n>:`.
- `file_name` takes the case file name as text, split at `/` and `\`. Before,
  `Path::file_name` did this; on Linux it does not split at `\`.

## Decisions

- 2026-12-26: Path parsing is plain text, not `std::path`. Reason: the
  Windows message strings must be testable on every OS. This machine is Linux;
  no Windows machine is available.
- 2026-12-26: The case file name is split at `\` on Linux too. A Linux case
  named `a\b.cir` would also match messages of `b.cir`. Accepted: such names
  are very rare, and LoHuWiKa writes the full path.
- 2026-12-26: `C:` without `\` or `/` after it is no drive (edge case of `rd.md`).

Rejected approach: search the first `:<n>:` anywhere in the message. Then
`error E1002: x:3: y` would become a location of a file `error E1002: x`.

## Tests

New in `crates/studio-core/tests/case_doc.rs` (Windows strings, every OS):
`windows_line_of_included_file_not_marked` (negative, C1: included file with
`\` and `/`, same name on drive `D:`, `rc.cir:x:` give `None`) and
`windows_line_of_case_with_drive_letter` (positive, C2: case path, file name,
`C:/`, `(line 7)`, drive without number, `C:` alone). Unix tests unchanged (C3).

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test case_doc`, before the fix | `test result: FAILED. 20 passed; 2 failed` (`another file: left: Some(4) right: None`; `left: None right: Some(3)` for `rc.cir:3:`) |
| same, after the fix | `test result: ok. 22 passed; 0 failed` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings` | `Finished`, no warnings (check only, no Windows binary run) |
| `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo deny check` | ok; `Finished`; `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --workspace --release --locked --no-fail-fast` (after merge of `dev` at `f281c0f`) | 41 test binaries, 519 passed, 0 failed, 10 ignored |

## Not verified on real Windows

- No test ran on Windows. The Windows target was only type-checked by clippy.
- Not checked: the real form of LoHuWiKa messages on Windows (drive letter,
  `\` or `/`, UNC paths `\\server\...`, verbatim paths `\\?\C:\...`). UNC paths
  have no drive colon, so the old split already worked; verbatim paths are
  not handled.
- Not checked: `Path::display` of the case on Windows equals the path
  LoHuWiKa writes. Windows CI runs the new tests.

Test changes: none (only new tests).

## Open points

- Verbatim paths `\\?\C:\...` in messages, if LoHuWiKa ever writes them.

Version impact: Z (bug fix). Last complete `PROGRESS.md`: commit `8d0c315`.
