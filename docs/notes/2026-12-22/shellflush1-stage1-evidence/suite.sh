#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
trial=$1
for entry in matrix tracked_shells; do
 name=probe
 if [[ $entry == tracked_shells ]]; then name=track; fi
 bash "$D/run.sh" "$trial$name" cargo test --release --offline -p solid-model --test sf "$entry" -- --exact --nocapture || exit $?
done
if [[ $trial != base ]]; then
 bash "$D/run.sh" "${trial}volumes" tools/gate/volumes.sh
 bash "$D/run.sh" "${trial}facade" cargo test --release --offline -p makepad-csg-brep-model
fi
