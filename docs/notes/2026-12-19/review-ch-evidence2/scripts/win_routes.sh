#!/bin/sh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch
for kind in fillet1_chamfer200 fillet200_intersect_disjoint cut_removes_edge_fillet200; do
  for side in main trial; do
    echo "== $side $kind start $(date)"
    python3 -I $R/scripts/win_replay.py $R/$side $R/out-main/route-$kind-free.solid $R/win/routes $side-$kind-free 3
    echo "== $side $kind exit $? end $(date)"
  done
done
