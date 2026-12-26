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
set -euo pipefail

awk '
  /^test result: / { results = 1 }
  /^---- .* stdout ----$/ { name = $0; sub(/^---- /, "", name); sub(/ stdout ----$/, "", name); next }
  /^(successes|failures):$/ { name = "" }
  index($0, "skipped: ") && index($0, "writable (root?)") {
    print "silent skip in CI: " (name == "" ? "(unknown test)" : name)
    found = 1
  }
  END {
    if (!results) { print "no test result in the log: no test ran" > "/dev/stderr"; exit 1 }
    exit found ? 1 : 0
  }
' "$@"
