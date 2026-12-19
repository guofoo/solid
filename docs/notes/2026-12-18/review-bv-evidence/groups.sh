#!/bin/zsh
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
H=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bv
cd /Users/edwardtan/git/solid-new/.worktrees/new/port1 || exit 9
run() {
  tag=$1; shift
  s=$(date +%s); echo "== $tag start $(date)" >> $H/runs.log
  "$@" > $H/run-$tag.txt 2>&1
  e=$?
  echo "== $tag exit $e seconds $(( $(date +%s) - s )) :: $*" >> $H/runs.log
  grep -E "^test result|demos:|FAILED|panicked" $H/run-$tag.txt | head -20 >> $H/runs.log
}
run guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
run bar cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::
run fields cargo test --release --offline -p solid -- fields:: panel_text:: patterns:: dimensions:: dimension_edit:: deferred_input:: edit_gate:: actions:: close_prompt:: save_hand::
run demos tools/gate/demos.sh demos/v0.7.sh demos/v0.11.sh demos/v0.14.sh demos/v0.20.sh demos/v0.31.sh demos/v0.34.sh
echo "== all done $(date)" >> $H/runs.log
