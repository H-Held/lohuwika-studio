#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
#
# Local full run with the verdict of CI (studio#040): all tests, all time
# classes, from the repository root.
#   1. all tests except speed_slow, in parallel (CI step "Test")
#   2. the speed_slow tests alone, --test-threads=1 (CI step "Test (wall
#      time, alone)"); the wall-time tests (redraw, studio#029; progress,
#      studio#058) need the CPU for themselves
#   3. scripts/check-skips.sh: no silent skip, and every test of
#      `cargo test -- --list` has a result line (no test dropped)
# Any red step makes the run red. No retry. Extra arguments go to every
# cargo test call before `--`, e.g. `-j 4`. Logs: $FULL_TEST_LOGS or a new
# folder in ${TMPDIR:-/tmp}; the last line names it.
set -euo pipefail

cd "$(dirname "$0")/.."
logs=${FULL_TEST_LOGS:-$(mktemp -d "${TMPDIR:-/tmp}/full-test.XXXXXX")}
mkdir -p "$logs"
cargo=(cargo test --workspace --release --locked "$@")
status=0

"${cargo[@]}" -- --list > "$logs/list.log"
"${cargo[@]}" --no-fail-fast -- --skip speed_slow --show-output 2>&1 | tee "$logs/test.log" || status=1
"${cargo[@]}" --no-fail-fast -- speed_slow --test-threads=1 --show-output 2>&1 | tee "$logs/slow.log" || status=1
scripts/check-skips.sh --list "$logs/list.log" "$logs/test.log" "$logs/slow.log" || status=1

if [ "$status" -eq 0 ]; then echo "full run: ok (logs: $logs)"; else echo "full run: FAILED (logs: $logs)"; fi
exit "$status"
