#!/bin/zsh
# The brief's runs, in the worktree, one after another.
B=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bw
cd /Users/edwardtan/git/solid-new/.worktrees/new/trialD || exit 1
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
one() {
  label=$1; shift
  out=$B/run-$label.txt
  date > $out
  s=$(date +%s)
  "$@" >> $out 2>&1
  rc=$?
  e=$(date +%s)
  date >> $out
  echo "exit $rc seconds $((e - s))" >> $out
  echo "$label	$rc	$((e - s))	$(grep -E '^test result|^demos:' $out | tr '\n' ' ')	$*" >> $B/runs.tsv
}
one build cargo build --release --offline -p solid -p solid-remote-client
one edit_gate cargo test --release --offline -p solid --bin solid -- edit_gate::
one fields cargo test --release --offline -p solid -- fields::
one bars cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::
one guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
one viewport cargo test --release --offline -p solid-viewport
one demos tools/gate/demos.sh demos/v0.3.sh demos/v0.12.sh demos/v0.22.sh demos/v0.31.sh demos/v0.33.sh demos/v0.34.sh
echo ALLDONE >> $B/runs.tsv
