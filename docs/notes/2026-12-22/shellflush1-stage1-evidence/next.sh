#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cp "$D/matrix.rs" crates/model/tests/sf.rs
python3 "$D/trace.py"
python3 "$D/where.py"
git add -- vendor
git commit -m 'Trial trace: identify the vertex writer on a single four-face junction'
trace=$(git rev-parse HEAD)
bash "$D/small.sh" K
git revert --no-edit 1d13dcb5
bash "$D/small.sh" base
git revert --no-edit "$trace"
git diff --exit-code fd2aad22 -- vendor
bash "$D/suite.sh" base
