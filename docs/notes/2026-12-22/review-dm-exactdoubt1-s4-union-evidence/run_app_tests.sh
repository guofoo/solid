#!/bin/sh
set -u
export CARGO_BUILD_JOBS=4
export RUST_TEST_THREADS=4
LOG="/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dm/app_tests.log"
echo "START $(date)"
t0=$(date +%s)
cargo test --release --offline -p solid --bin solid -- \
  mass_properties:: \
  export:: \
  fields:: \
  measurement:: \
  refresh::tests::approx1:: \
  tests::seam:: \
  tests::clocks:: \
  tests::temp_places:: \
  tests::sources:: \
  tests::new_features:: \
  tests::window:: \
  tests::demo_lines:: \
  refresh::tests::approx1::routes_come_from_the_code_s_list \
  edit_gate::tests::the_table_holds_every_input \
  refresh::tests::meanings:: \
  refresh::tests::seed_off::table::the_table_holds_every_entry \
  tests::toolbar_wrap::every_toolbar_button_is_whole \
  visit::tests::savehand::first_save_without_a_path \
  visit::tests::savehand::save_with_work_in_hand \
  visit::tests::savehand::size_of_the_inventory \
  editor_entry::tests::transition::support_replies_keep_the_tool_ending \
  editor_entry::tests::endings::every_end_as_shown \
  editor_entry::tests::endings::every_end_with_every_bar_reply \
  refresh::tests::field_numbers::intent::operations::text_input_operations_stay_in_the_table \
  senders::field_exits \
  senders::saves \
  senders::held \
  senders::replies \
  sketch_tools::relations::close_tests::worker::exits:: \
  refresh::tests::field_numbers::intent::operations::visits::unheld:: \
  > "$LOG" 2>&1
rc=$?
dt=$(( $(date +%s) - t0 ))
echo "END $(date) EXIT=$rc ELAPSED=${dt}s"
/usr/bin/grep -E "test result:|FAILED|panicked at" "$LOG" | tail -n 30
exit $rc
