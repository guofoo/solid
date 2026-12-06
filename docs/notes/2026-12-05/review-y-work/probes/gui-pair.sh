#!/bin/sh
S=/private/tmp/claude-501/s/283008210176/scratchpad/reviewY
cd $S
for f in $(cat $1); do
  b=$(basename $f .solid)
  for side in main branch; do
    if [ $side = main ]; then bin=/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-b9f1f85e; else bin=$S/bin; fi
    sh probes/run-ui.sh $bin $f g-$side-$b opensave.py > logs/g-$side-$b.log 2>&1
  done
  m=$(grep "STATUS\|OPEN-REFUSED" logs/g-main-$b.log); r=$(grep "STATUS\|OPEN-REFUSED" logs/g-branch-$b.log)
  if cmp -s g-main-$b-saved.solid g-branch-$b-saved.solid && [ "$m" = "$r" ]; then echo "SAME $b"; else echo "DIFF $b"; fi
done
