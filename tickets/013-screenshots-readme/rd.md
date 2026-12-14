# 013 - Screenshots, README pictures and social preview images

- Status: in-progress
- Difficulty: easy (scripted screenshots, README edits)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/013-screenshots
- Merge into: dev
- Needs: studio#008 (waveform view on `dev`); studio#015 (editor on `dev`)
- Related: studio#011 (adds `esp32-demo.png` with release 0.2.0), MSpice#073 (website uses the images), MSpice#059
- Decision: none
- Version impact: Z

## Goal

GitHub pages of all repositories and the website show what the product does.

## Requirements

- R1: Screenshot script (kittest snapshot or `--screenshot <file>` option of
  the app in test builds) produces `docs/img/`: `waveform.png` (buck
  example of MSpice#059, or an own netlist if 059 is not merged),
  `editor.png`, `about.png`. Size 1600 × 1000. `esp32-demo.png` comes later
  with studio#011 (release 0.2.0).
- R2: Script runs in CI-like way: same inputs give same pictures (fixed
  window size, fixed theme, fixed fonts).
- R3: Studio `README.md`: pictures at the top with alt text.
- R4: Social preview image `docs/img/social-preview.png`, 1280 × 640, product
  name and one screenshot. Copies for MSpice, emu, eda go into MSpice#073
  `site/img/` (same ticket owner copies them there by PR on MSpice `dev`, or
  hands them to Henry).
- R5: PNG files ≤ 500 KB each.

## Edge cases and errors

- Script run without the example result: script fails with `screenshot: run the buck example first (<path> missing)`.

## Affected areas

- `docs/img/` (new), screenshot script under `scripts/` or test, `README.md`.

## Out of scope

- Upload of the social preview in repository settings (Henry, admin only).

## Decisions and assumptions

- 2026-12-09: Light theme for screenshots (assumed).
