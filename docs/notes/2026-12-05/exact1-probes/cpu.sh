#!/bin/bash
S=/private/tmp/claude-501/s/283008210176/scratchpad/exact1
B=$S/target/release/build/solid-model/0cd0c49483314f63/out/exact1-0cd0c49483314f63
cd $S/copy/crates/model
for spec in "0 adapter" "20 adapter" "20 1e-16" "20 0"; do
  set -- $spec
  if [ "$2" = adapter ]; then T="X=1"; else T="EXACT1_TOL=$2"; fi
  echo "reps $1 tolerance $2:"
  env $T EXACT1_MODE=cpu EXACT1_REPS=$1 EXACT1_LIST=$S/probes/corpus.txt /usr/bin/time -p $B --nocapture 2>&1 | grep -E "^(user|sys)|SKETCHES|test result"
done
