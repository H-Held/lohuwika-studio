# 016 - Summary

- Result: done. `scripts/package.sh` (Linux x86_64) and `scripts/package.ps1`
  (Windows) build `lohuwika-studio-<version>-<target>.tar.gz` / `.zip` with the
  `lohuwika-studio` binary, `LICENSE`, `THIRD_PARTY.md`, `README.md`,
  `CHANGELOG.md`, and a line in `dist/SHA256SUMS`. Same rules as LoHuWiKa#077:
  clean tree, version tag check, commit time stamps, sorted entries, the
  `SHA256SUMS` line replaced. README section "Download and LoHuWiKa" (R4).
  `.gitignore`: `/dist/`.
- Merged into: `dev` 2026-12-14 (after studio#004, the README names its `lohuwika_path`)
- Version impact: Z
- Last complete progress: `tickets/016-release-archives/PROGRESS.md` on this
  branch before the merge.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | LoHuWiKa link = `https://github.com/H-Held/lohuwika/releases` | valid now; the website download page needs Pages (Henry switches it on) |
| 2026-12-11 | C7 checks the link text offline, not over the network | tests run without network; the URL is fixed in the test |
| 2026-12-11 | archive check compares the binary bytes instead of running it | Studio has no `--version`; it opens a window |
| 2026-12-11 | README names `lohuwika_path` (File > Settings) from studio#004 | merge 016 after 004, so the README is right on `dev` |
| 2026-12-11 | `package.sh` refuses non-Linux systems (`only Linux x86_64 is supported`); packaging tests run on Linux and Windows, macOS checks the refusal | CI macOS 15 (arm64) failed with `only x86_64 is supported`; R1 names Linux and Windows only |
| 2026-12-13 | Merged without a screenshot | eval.md of 016 has no screenshot check; Henry (mail to Dennis, 2026-12-13) allowed merging 004 and 016 without his screenshot |
| 2026-12-13 | README after merge with studio#003: "Import" section first, then "Download and LoHuWiKa" | both sections kept, order of the merge |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --locked` (after merge with `origin/dev` `05add41`) | 140 passed, 0 failed, 1 ignored |
| `crates/studio-app/tests/package.rs` | 9 tests: C1 to C8 plus missing file and tag check, all pass |
| real run on the repository (2026-12-11) | `sha256sum -c` OK, five files, no home path in the binary |

## Test changes

None.

## Not verified, open points

- `package.ps1` on a real Windows machine outside CI (CI Windows job green).
