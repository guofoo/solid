set -eu
source "$D/r7/timer"
D="$S/verified"
mkdir -p "$D"
run_suite engine cargo test --release --offline -p solid-engine --no-fail-fast
run_suite controls cargo test --release --offline -p solid-model --test copy_frames --test removealone1 --test copykept
run_suite volumes tools/gate/volumes.sh
run_suite guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
run_suite model cargo test --release --offline -p solid-model --no-fail-fast
if grep 'the_testers_resized_pillow_blocks.*FAILED' "$D/model.stdout";then
 run_suite pillow cargo test --release --offline -p solid-model --test exact_profiles
fi
date;git status --short
