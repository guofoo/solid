#!/bin/sh
Z=/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ
for which in head main; do
  mkdir -p $Z/out-$which
  cd $Z/$which
  date
  RZ_LIST=$Z/oldlist-all.txt RZ_ROOT=$Z/old RZ_OUT=$Z/out-$which CARGO_TARGET_DIR=$Z/target-$which CARGO_BUILD_JOBS=6 \
    cargo test --release --offline -p solid-model --test rz_probe -- --nocapture > $Z/run-probe-$which.log 2>&1
  echo "$which exit $?"
done
date
