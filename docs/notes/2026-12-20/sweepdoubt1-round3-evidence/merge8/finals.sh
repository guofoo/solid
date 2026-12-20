set -u
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
git rev-parse HEAD > "$F/commit"
for run in engine model about guards volumes; do
  file="$F/$run"
  date > "$file.time"
  case "$run" in
   model) cargo test --release --offline --no-fail-fast -p solid-model --test sweep_measures --test exact_profiles --test sweep_loft_draft --test loftnames --test face_sketch --test reference_planes --test sketch_tools --test named_files --test refsay --test delete_table --test approx1 --test bracket_digits --test clamp_digits --test digits --test finish --test finish_edges --test fillet_runs_on --test loft_grids --test loftsides --test loftcopies --test refgone --test chamferend --test release_reference --test patterns --test repeat_history --test repeatin1 --test repeattoggle1 --test delete_references --test cylinder_holes > "$file.log" 2>&1 ;;
   about) cargo test --release --offline -p solid -- mass_properties::about:: > "$file.log" 2>&1 ;;
   volumes) tools/gate/volumes.sh > "$file.log" 2>&1 ;;
   guards) cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: > "$file.log" 2>&1 ;;
   *) cargo test --release --offline --no-fail-fast -p "solid-$run" > "$file.log" 2>&1 ;;
  esac
  status=$?
  echo "$status" > "$file.exit"
  date >> "$file.time"
  echo "$run $status"
  cat "$file.time"
  tail -5 "$file.log"
done
