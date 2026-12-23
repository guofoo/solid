#!/bin/zsh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv
W=/Users/edwardtan/git/solid-new/.worktrees/new/frameM
cd $W || exit 9
for p in off noextend noinset noop; do
  git apply $R/takeout/$p.diff || { echo "apply $p failed"; exit 8; }
  if [ $p = noextend ]; then
    REVIEW_DV_LIST=$R/probes/list_23.txt REVIEW_DV_TRACKED=$R/probes/tracked_list.txt REVIEW_DV_OUT=$R/out/noextend $R/run.sh model-$p $W cargo test --release --offline -p solid-model --test shell_flush --test shell_walls --test shell_documents --test review_dv
  else
    $R/run.sh model-$p $W cargo test --release --offline -p solid-model --test shell_flush --test shell_walls
  fi
  git apply -R $R/takeout/$p.diff || { echo "revert $p failed"; exit 7; }
  echo "$p restored: status [$(git status --short | tr '\n' ' ')]"
done
