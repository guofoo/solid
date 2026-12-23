#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
python3 "$D/glue.py"
git add -- vendor
git commit -m 'Trial trace: locate the two corner writes and the glue call'
bash "$D/small.sh" glue
git revert --no-edit HEAD
git diff --exit-code fd2aad22 -- vendor
python3 "$D/fguard.py"
git add -- vendor
git commit -m 'Trial F: refuse inner plane trims with a vertex off the carrier'
bash "$D/small.sh" F
bash "$D/suite.sh" F
