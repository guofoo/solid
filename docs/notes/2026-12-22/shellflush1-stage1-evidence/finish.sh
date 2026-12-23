#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
git diff --exit-code -- vendor
git diff fd2aad22 7232a9a8 -- vendor > "$D/F.diff"
git diff fd2aad22 1d13dcb5 -- vendor > "$D/K.diff"
cp "$D/ends.rs" crates/model/tests/sf.rs
for trial in F base K; do
 case $trial in
  base) git apply -R "$D/F.diff"; git diff --exit-code fd2aad22 -- vendor ;;
  K) git apply "$D/K.diff"; git diff --exit-code 1d13dcb5 -- vendor ;;
 esac
 bash "$D/run.sh" "${trial}endprobe" cargo test --release --offline -p solid-model --test sf matrix -- --exact --nocapture
 if [[ $trial != base ]]; then
  bash "$D/run.sh" "${trial}step" cargo test --release --offline -p solid-model --test shell_documents step_walls_meet_the_shoulder_at_their_own_planes
 fi
done
git apply -R "$D/K.diff"
git apply "$D/F.diff"
git diff --exit-code -- vendor
