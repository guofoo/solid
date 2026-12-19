#!/bin/sh
# usage: ten.sh LABEL  -- builds the six targets in reviewP as they stand and runs the ten tests
D=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bx
W=/Users/edwardtan/git/solid-new/.worktrees/new/reviewP
cd $W || exit 9
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
git status --short
git diff | /usr/bin/grep -E "^[-+][^-+]" | /usr/bin/grep -E "ALLOWANCE|build\(|build_within" 
date
cargo test --release --offline -p solid-engine --lib --test exact --test shell_offset --test names --test shell_round --test exact_limits --no-run > $D/ten-$1-build.log 2>&1 || { echo build failed; /usr/bin/tail -30 $D/ten-$1-build.log; exit 1; }
exe() { /usr/bin/grep "Executable $1 " $D/ten-$1-build.log 2>/dev/null; /usr/bin/sed -n "s/.*Executable $1 (\(.*\))/\1/p" $D/ten-$LABEL-build.log; }
LABEL=$1
cd crates/engine
run() { # target-pattern names...
  t=$1; shift
  bin=$W/$(/usr/bin/sed -n "s|.*Executable $t (\(.*\))|\1|p" $D/ten-$LABEL-build.log)
  echo "-- $t"
  $bin --exact "$@" --test-threads=4 2>&1 | /usr/bin/grep -E "^test .* (ok|FAILED)$|test result|panicked at|^assertion|^  left|^ right" 
}
run "unittests src/lib.rs" extrusion_end::cap::a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop
run "tests/exact.rs" the_ten_trial_bodies_have_the_measures_of_their_analytic_surfaces cylinder_picks_belong_to_two_rims_two_caps_and_one_wall a_ball_pointed_cone_and_nearly_horn_torus_keep_their_true_faces_and_outward_normals
run "tests/shell_offset.rs" steep_draft_keeps_its_normal_offset a_picked_small_cap_never_seals_the_cavity the_same_frustum_as_a_primitive_has_the_same_offset_volume
run "tests/names.rs" placing_a_tagged_round_body_keeps_its_exact_surface_and_owner
run "tests/shell_round.rs" round_shell_keeps_outer_and_inner_face_owners_after_placement
run "tests/exact_limits.rs" ordinary_rows_bolt_circles_and_perforated_plates_finish_exactly
date
