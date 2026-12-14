# 016 - Release archives of Studio with checksums

- Status: done
- Difficulty: easy (same pattern as LoHuWiKa#077)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/016-release-archives
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#077 (same scripts and rules; copy its pattern if merged first), LoHuWiKa#073
- Decision: none
- Version impact: Z

## Goal

0.1.0 ships per-repository downloads. Studio needs its archives.

## Requirements

- R1: `scripts/package.sh` / `scripts/package.ps1`: archive
  `dist/lohuwika-studio-<version>-<target>.tar.gz|zip` with the app binary,
  `LICENSE`, `THIRD_PARTY.md`, `README.md`, `CHANGELOG.md`.
- R2: `dist/SHA256SUMS` as LoHuWiKa#077 R2.
- R3: Byte-identical archives from the same commit (as LoHuWiKa#077 R3).
- R4: README: Studio needs LoHuWiKa (link to its download); where to set its path.

## Edge cases and errors

- Dirty working tree: `package: working tree not clean`, exit 1.

## Affected areas

- `scripts/` (new), `README.md`, `.gitignore`.

## Out of scope

- Installer, signing, CI wiring under `.github/`.

## Decisions and assumptions

- 2026-12-09: Same script names and rules as LoHuWiKa#077 (assumed).
