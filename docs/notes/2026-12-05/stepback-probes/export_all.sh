#!/bin/sh
# stepback probe: export every part's STEP by the command line (as demos/v0.27.sh does), then a
# second-generation STEP from that STEP, and measure both files with the repository's independent
# Python oracle (crates/engine/tests/step_readback/check.py). Copies only; never the originals.
set -u
S=/private/tmp/claude-501/s/283008210176/scratchpad/stepback
W=/Users/edwardtan/git/solid-new/.worktrees/v016
APP=$W/target/release/solid
OUT=$S/exports
mkdir -p "$OUT" "$S/data" "$S/locks"
export SOLID_DATA_DIR=$S/data SOLID_LOCK_DIR=$S/locks MAKEPAD_HIDE_WINDOWS=1
: > "$OUT/exports.tsv"
for f in $W/tools/gate/parts/*.solid $W/samples/*.solid $W/app/tests/data/exchange-coupon.solid; do
  case "$f" in
    */tools/gate/parts/*) tag=gate-$(basename "$f" .solid) ;;
    */samples/*) tag=sample-$(basename "$f" .solid) ;;
    *) tag=coupon-$(basename "$f" .solid) ;;
  esac
  cp "$f" "$OUT/$tag.solid"
  ( cd "$OUT" && "$APP" --export-step "$tag.step" "$tag.solid" > "$tag.export.log" 2>&1 ); st=$?
  msg=$(tr '\n' ' ' < "$OUT/$tag.export.log")
  if [ -f "$OUT/$tag.step" ]; then
    oracle=$(python3 -B $W/crates/engine/tests/step_readback/check.py "$OUT/$tag.step" 2>&1 | tr '\n' ' ')
    ( cd "$OUT" && "$APP" --export-step "$tag-second.step" "$tag.step" > "$tag-second.export.log" 2>&1 ); st2=$?
    if [ -f "$OUT/$tag-second.step" ]; then
      oracle2=$(python3 -B $W/crates/engine/tests/step_readback/check.py "$OUT/$tag-second.step" 2>&1 | tr '\n' ' ')
    else oracle2="(no second file)"; fi
  else oracle="(no file)"; st2=-; oracle2=-; fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$tag" "$st" "$msg" "$oracle" "$st2" "$oracle2" >> "$OUT/exports.tsv"
  echo "done $tag exit $st"
done
