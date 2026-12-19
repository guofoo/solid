#!/bin/zsh
# Each take-out alone in the private copy, with its own target; restored after each.
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
H=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bv
cd $H/copy/head || exit 9
run() {
  t=$1; shift
  if [[ $t == base ]]; then python3 $H/takeout.py restore; else python3 $H/takeout.py apply $t; fi
  s=$(date +%s); echo "== $t start $(date)" >> $H/takeouts.log
  cargo test --release --offline -p solid -- "$@" --nocapture > $H/takeout-$t.txt 2>&1
  e=$?
  echo "== $t exit $e seconds $(( $(date +%s) - s )) filters $*" >> $H/takeouts.log
  grep -E "^test result|panicked at|WRONG|wrong file|CUT 150 483|faults|cells" $H/takeout-$t.txt | head -40 >> $H/takeouts.log
}
run T1 field_numbers::intent::operations::bt_empty_operations
run T2 field_numbers::intent::operations::changes_back_to_the_given_text
run T3 bar_answers::numbers::every_construction_word_survives_the_bar
run T4 field_numbers::intent::operations::handover:: tests::sources::one_place_hands_events_to_the_widgets
run T5 field_numbers::intent::operations::handover::changed_without_the_event
run base field_numbers::intent::operations::bt_empty_operations field_numbers::intent::operations::changes_back_to_the_given_text bar_answers::numbers::every_construction_word_survives_the_bar field_numbers::intent::operations::handover::question_focus_and_save field_numbers::intent::operations::handover::changed_without_the_event tests::sources::one_place_hands_events_to_the_widgets
python3 $H/takeout.py restore >> $H/takeouts.log
echo "== done $(date)" >> $H/takeouts.log
