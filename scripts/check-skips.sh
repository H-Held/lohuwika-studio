#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
#
# Silent skips in CI (studio#032, R2):
#   cargo test ... -- --show-output | tee test.log
#   scripts/check-skips.sh test.log [more.log ...]
# Reads `cargo test --show-output` logs (files, or stdin without arguments).
# Fails with "silent skip in CI: <test>" for every test that printed a line
# with "skipped: " and "writable (root?)" (read-only tests as root,
# studio#023). Also fails when the logs have no "test result:" line: then no
# test ran, and "no skip" would prove nothing.
#
# Dropped tests (studio#040, R2):
#   cargo test ... -- --list > list.log
#   scripts/check-skips.sh --list list.log test.log [more.log ...]
# Also fails with "missing test in full run: <test>" for every test of
# list.log (lines "<name>: test") without a result line
# ("test <name> ... ok", "FAILED" or "ignored") in the logs. Names are
# counted: a name in two test binaries needs two result lines.
# Other output on the same line does not hide a result (studio#059): text
# before "test <name> ... ", text after the result word, or text between
# "... " and the result word, which may then also start the next line.
# libtest prints "test <name> ... " only when the test has ended (parallel
# runs), so this never counts a test that did not run.
set -euo pipefail

list=/dev/null
if [ "${1:-}" = --list ]; then
  list=${2:?"--list needs a file"}
  test -r "$list" || { echo "cannot read test list: $list" >&2; exit 2; }
  shift 2
fi

awk -v list="$list" '
  BEGIN {
    while ((getline line < list) > 0) {
      if (sub(/: test$/, "", line)) { want[line]++; listed = 1 }
    }
    if (list != "/dev/null" && !listed) { print "no test in the list: " list > "/dev/stderr"; exit 1 }
  }
  /^test result: / { results = 1 }
  # Result of the test named on an earlier line, at the start of this one.
  pending != "" && /^(ok|FAILED|ignored)/ { ran[pending]++; pending = "" }
  index($0, " ... ") {
    for (t in want) {
      at = index($0, "test " t " ... ")
      if (!at) continue
      rest = substr($0, at + length(t) + 10)
      if (rest ~ /^(ok|FAILED|ignored)/ || rest ~ /(ok|FAILED)$/ || rest ~ /ignored(, .*)?$/) ran[t]++
      else pending = t
    }
  }
  /^---- .* stdout ----$/ { name = $0; sub(/^---- /, "", name); sub(/ stdout ----$/, "", name); next }
  /^(successes|failures):$/ { name = "" }
  index($0, "skipped: ") && index($0, "writable (root?)") {
    print "silent skip in CI: " (name == "" ? "(unknown test)" : name)
    found = 1
  }
  END {
    if (!results) { print "no test result in the log: no test ran" > "/dev/stderr"; exit 1 }
    for (t in want) {
      if (ran[t] < want[t]) { print "missing test in full run: " t; found = 1 }
    }
    exit found ? 1 : 0
  }
' "$@"
