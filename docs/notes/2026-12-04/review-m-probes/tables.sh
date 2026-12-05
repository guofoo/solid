#!/bin/bash
# Review M: the tables on the merged tree, each with its wall time.
cd /Users/edwardtan/git/solid-new/.worktrees/v018
L=/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/${TAG:-t}
mkdir -p $L
one(){ n=$1; shift; s=$(date +%s); CARGO_BUILD_JOBS=6 cargo test --release --offline "$@" > $L/$n.log 2>&1; echo "EXIT $? $(( $(date +%s)-s ))s" >> $L/$n.log; }
for which in ${WHICH:-plane facet ties app}; do
case $which in
plane) one plane -p solid-engine --test plane_frames;;
facet) one facet -p solid-engine --test facet_table;;
ties) one ties -p solid-model --test ties;;
app) one app -p solid -- visit::tests refresh::tests::meanings edge_edit::tests;;
delete) one delete -p solid-model --test delete_table;;
esac
done
date
