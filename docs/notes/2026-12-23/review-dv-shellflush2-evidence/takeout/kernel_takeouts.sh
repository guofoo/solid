#!/bin/zsh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv
cd $R/kernel || exit 9
for p in off noinset noextend noop; do
  git apply -p3 $R/takeout/$p.diff || { echo "apply $p failed"; exit 8; }
  $R/run.sh kernel-$p $R/kernel cargo test --release --offline --manifest-path $R/kernel/Cargo.toml
  git apply -p3 -R $R/takeout/$p.diff || { echo "revert $p failed"; exit 7; }
  diff -r $R/kernel/src /Users/edwardtan/git/solid-new/.worktrees/new/frameM/vendor/csg_brep/src > /dev/null && echo "$p restored, src identical to the trial"
done
