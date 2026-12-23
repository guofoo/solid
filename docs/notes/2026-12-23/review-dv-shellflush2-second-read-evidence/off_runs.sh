#!/bin/zsh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv
W=/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm
cd $W || exit 9
git apply $R/takeout/off.diff || exit 8
mkdir -p $R/r2/out/off
REVIEW_DV_LIST=$R/r2/list.txt REVIEW_DV_TRACKED=$R/r2/tracked_list.txt REVIEW_DV_OUT=$R/r2/out/off $R/r2/run.sh off-probe $W cargo test --release --offline -p solid-model --test review_dv -- --nocapture
$R/r2/run.sh off-tests $W cargo test --release --offline --no-fail-fast -p solid-model --test shell_flush --test shell_mitres
git apply -R $R/takeout/off.diff || exit 7
echo "off restored: status [$(git status --short | tr '\n' ' ')]"
