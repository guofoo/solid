#!/bin/sh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch
for side in main trial; do
  for use in used free; do
    echo "== $side $use start $(date)"
    python3 -I $R/scripts/win_replay.py $R/$side $R/out/walkup-w60-$use.solid $R/win/replay $side-$use 10
    echo "== $side $use exit $? end $(date)"
  done
done
