#!/bin/zsh
# corpus-run.sh <copy main|branch>
R=/private/tmp/claude-501/s/283008210176/scratchpad/reviewY
for set in ${SETS:-corpus corpus2 old}; do
  o=$R/replay/out/$1-$set; rm -rf $o; mkdir -p $o
  (cd $R/replay/$1 && REVIEW_NO_BODIES=1 REVIEW_INPUTS=$R/parts/$set REVIEW_RESULTS=$o CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid-model --test review_corpus -- --nocapture > $R/replay/logs/corpus-$1-$set.log 2>&1); echo "$1 $set exit $? $(ls $o | wc -l)"
done
