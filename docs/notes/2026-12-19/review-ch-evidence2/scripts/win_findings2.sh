#!/bin/sh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch
for kind in cut_removes_edge_fillet200 fillet1_chamfer200 fillet200_intersect_disjoint; do
  for use in free used; do
    for side in main2 trial2; do
      echo "== $side $kind $use start $(date)"
      python3 -I $R/scripts/win_replay.py $R/$side $R/out-main/route-$kind-$use.solid $R/win2/findings $side-$kind-$use 3
      echo "== $side $kind $use exit $? end $(date)"
    done
  done
done
