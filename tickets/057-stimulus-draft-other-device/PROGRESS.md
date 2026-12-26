# Progress 057

- 2026-12-26: Confirmed by test first: `draft_dropped_with_its_device`,
  `draft_moves_with_its_device`, `draft_dropped_on_reload_and_other_project`
  failed on origin/dev (`test result: FAILED. 1 passed; 3 failed`).
- Fix: drafts cleared in `load` and on "Reload"; on device removal the
  draft of that device goes and later ones move one index down; "Remove
  stimulus" drops the draft of that drive.
- Next: full run, CI, merge.
