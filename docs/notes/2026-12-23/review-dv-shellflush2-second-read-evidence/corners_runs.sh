#!/bin/zsh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv
W=/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm
mkdir -p $R/r2/out/corners-on $R/r2/out/corners-off
SHELL_CORNERS_RECORD=$R/r2/out/corners-on $R/r2/run.sh corners-record-on $W cargo test --release --offline -p solid-model --test shell_corners
cd $W && git apply $R/takeout/off.diff || exit 8
SHELL_CORNERS_RECORD=$R/r2/out/corners-off $R/r2/run.sh corners-record-off $W cargo test --release --offline -p solid-model --test shell_corners
cd $W && git apply -R $R/takeout/off.diff || exit 7
echo "off restored: status [$(git status --short | tr '\n' ' ')]"
$R/r2/run.sh corners-assert $W cargo test --release --offline -p solid-model --test shell_corners
$R/r2/run.sh volumes $W tools/gate/volumes.sh
$R/r2/run.sh restored-tests $W cargo test --release --offline --no-fail-fast -p solid-model --test shell_flush --test shell_mitres
