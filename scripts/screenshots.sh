#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
#
# Pictures for docs/img (studio#013):
#   LOHUWIKA_BIN=<lohuwika> scripts/screenshots.sh   run buck example, then pictures
#   scripts/screenshots.sh                       pictures from an earlier result
#   scripts/screenshots.sh --check               only render twice and compare
# Result: target/screenshots/buck.csv (lohuwika run of
# crates/studio-app/examples/buck-12v-to-5v.cir). Renders twice into
# target/screenshots/run1 and run2; byte difference = failure (R2). Then copies
# to docs/img. Graphics: wgpu adapter of egui_kittest (CPU adapter first).
# WGPU_BACKEND=gl with Mesa llvmpipe = software rendering, no GPU needed.
set -euo pipefail

fail() { echo "screenshot: $*" >&2; exit 1; }

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
work="target/screenshots"
result="$work/buck.csv"
netlist="crates/studio-app/examples/buck-12v-to-5v.cir"
check_only=0
[ "${1:-}" = "--check" ] && check_only=1

mkdir -p "$work"
if [ -n "${LOHUWIKA_BIN:-}" ]; then
  "$LOHUWIKA_BIN" run "$netlist" -o "$result" > /dev/null || fail "lohuwika run of $netlist failed"
fi
[ -f "$result" ] || fail "run the buck example first ($result missing)"

cargo build --release --locked -p lohuwika-studio --example screenshots
for run in run1 run2; do
  rm -rf "${work:?}/$run"
  target/release/examples/screenshots "$result" "$work/$run"
done
for file in "$work"/run1/*.png; do
  name="$(basename "$file")"
  cmp -s "$file" "$work/run2/$name" || fail "not deterministic: $name differs between two runs"
done
echo "screenshot: two runs byte-identical"
[ "$check_only" = 1 ] && exit 0
mkdir -p docs/img
cp "$work"/run1/*.png docs/img/
echo "screenshot: docs/img updated"
