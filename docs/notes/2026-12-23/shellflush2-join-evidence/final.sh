set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
test -z "$(git status --short)"
cp vendor/csg_brep/src/kernel.rs "$D/kernel/src/kernel.rs"
cp vendor/csg_brep/src/offset/offset_executive/{p2,step_gaps,inset_mitre}.rs "$D/kernel/src/offset/offset_executive/"
diff -qr vendor/csg_brep/src "$D/kernel/src"
python3 "$D/stage2/off.py" "$D/kernel"
result=0
bash "$S/run.sh" kernel_off cargo test --release --offline --manifest-path "$D/kernel/Cargo.toml" --lib inset_mitre || result=$?
cp vendor/csg_brep/src/kernel.rs "$D/kernel/src/kernel.rs"
test "$result" = 101
grep 'both triples must bound' "$S/kernel_off.out"
diff -qr vendor/csg_brep/src "$D/kernel/src"
python3 "$D/stage2/off.py" vendor/csg_brep
result=0
bash "$S/run.sh" final_off cargo test --release --offline --no-fail-fast -p solid-model --test shell_flush --test shell_mitres || result=$?
cp "$D/kernel/src/kernel.rs" vendor/csg_brep/src/kernel.rs
git diff --exit-code -- vendor
test "$result" = 101
test -z "$(git status --short)"
set +e
bash "$S/run.sh" kernel cargo test --release --offline --manifest-path "$D/kernel/Cargo.toml"
bash "$S/run.sh" final_model cargo test --release --offline -p solid-model --no-fail-fast --test shell_flush --test shell_mitres --test shell_corners --test shell_documents --test shell_walls --test chamfer_runs
bash "$S/run.sh" roundtrip cargo test --release --offline -p solid-model --test sketch_file_roundtrip every_tracked_part_round_trips
bash "$S/run.sh" volumes tools/gate/volumes.sh
bash "$S/run.sh" engine cargo test --release --offline --no-fail-fast -p solid-engine
