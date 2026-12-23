#!/bin/zsh
# Each take-out alone: apply, run its row, restore with git checkout, next.
W=/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ
P=/private/tmp/claude-501/s/283008210176/scratchpad/opus/mirrorfuse1-r5/r6
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cd $W
for pair in \
  "allowance apart::cylinders_a_hundred_millionth_apart_in_a_plate_take_a_radial_hole" \
  "unaccounted class::a_cut_and_a_copy_across_the_mirrored_end_fail_in_mains_words" \
  "given_back class::a_cut_and_a_copy_across_a_joined_cap_fail_in_mains_words" \
  "moved class::a_cut_and_a_copy_across_a_joined_cap_fail_in_mains_words" \
  "later_alone class::a_cut_of_the_whole_section_holds_the_end_under_a_turned_copy" \
  "tool class::a_cut_and_a_copy_across_the_mirrored_end_fail_in_mains_words" \
  "joined_inside apart::a_flush_copy_takes_part_of_the_side_and_the_pick_fails_in_mains_words" \
  "whole class::a_whole_side_of_a_notched_octagon_keeps_its_centred_hole_on_both_copies"; do
  t=${pair%% *}; f=${pair#* }
  python3 $P/takeout6.py $t || { echo "$t: recipe did not apply"; exit 1; }
  echo "== $t ($f) start $(date +%T)"
  cargo test --release --offline -p solid-model --test copy_frames $f -- --exact > $P/takeout-$t.log 2>&1
  echo "exit $?"; /usr/bin/grep -E "panicked at|^(row|called|assertion|Hole|  left|  right|Circle|Square)" -A2 $P/takeout-$t.log | head -6; /usr/bin/grep "test result" $P/takeout-$t.log
  git checkout -- crates/engine/src/names/frames/extent/siblings.rs
  git diff --quiet || { echo "tree not clean after $t"; exit 1; }
done
echo "== restored, start $(date +%T)"
cargo test --release --offline -p solid-model --test copy_frames > $P/takeout-restored.log 2>&1
echo "exit $?"; /usr/bin/grep "test result" $P/takeout-restored.log
