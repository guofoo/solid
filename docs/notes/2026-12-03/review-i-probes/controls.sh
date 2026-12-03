set -eu
export TMPDIR="$O/tmp" SOLID_DATA_DIR="$O/data/controls" SOLID_LOCK_DIR="$O/locks/controls" CARGO_BUILD_JOBS=6
for term in 'tests::temp_places' 'typed_line_tests' 'dimension_edit::tests::another_dimension_and_undo' 'dimension_edit::tests::two_values' 'dimension_edit::tests::escape_clears' 'dimension_edit::tests::queued_extrude' 'sketch_tools::on_curve::tests' 'plane_with_nothing_picked' 'every_number_of_a_body' 'a_feature_inside_a_part_takes' 'status_explains_a_picked_part' 'seam::'; do
    cargo test --release --offline -p solid --bin solid "$term" -- --nocapture || exit 1
done
