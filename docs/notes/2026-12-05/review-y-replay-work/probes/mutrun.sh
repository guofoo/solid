#!/bin/zsh
# usage: mutrun.sh <mut>  -> logs/mut-<mut>-<test>.log, one summary line
m=$1
for t in trim_meetings sketch_more exact_profiles part_references; do
  RY_MUT=$m SOLID_TRIM_CHECKS=1 cargo test --release --offline -p solid-model --test $t -- --nocapture > ../logs/mut-$m-$t.log 2>&1
  echo "$m $t applied=$(grep -c RY-MUT-APPLIED ../logs/mut-$m-$t.log) checked=$(grep -c TRIM-CHECKED ../logs/mut-$m-$t.log) inv=$(grep -c 'invariant:' ../logs/mut-$m-$t.log) $(grep 'test result' ../logs/mut-$m-$t.log | sed 's/test result: //;s/; 0 ignored.*//')"
done
