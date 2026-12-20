#!/bin/sh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch
for use in used free; do
  echo "== trial $use start $(date)"
  python3 -I $R/scripts/win_replay.py $R/trial $R/out/walkup-w60-$use.solid $R/win/replay2 trial-$use 10
  echo "== trial $use exit $? end $(date)"
done
