#!/bin/zsh
# usage: unit.sh [<name>...] ; applies take-outs, runs engine lib shell:: tests, restores
D=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dz
WT=/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm
label=unit-$(echo "$@" | tr ' ' '+')
for n in "$@"; do python3 $D/takeout/takeout.py $WT $n || exit 2; done
$D/run.sh $WT $label cargo test --release --offline -p solid-engine --lib shell::
/usr/bin/grep -E "panicked at|^test .* FAILED|^test result|^START|^END" $D/logs/$label.log | head -20
(cd $WT && git checkout -- crates/engine/src && git status --short)
