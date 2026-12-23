#!/bin/zsh
# usage: one.sh <name> [<name2>] ; applies the take-out(s), runs, restores
D=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dz
WT=/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm
label=out-$(echo "$@" | tr ' ' '+')
for n in "$@"; do python3 $D/takeout/takeout.py $WT $n || exit 2; done
(cd $WT && git diff --stat)
REVIEW_DZ_LIST=${LIST:-$D/lists/tk.txt} REVIEW_DZ_OUT=$D/out/${PFX:-tk}-$label.tsv $D/run.sh $WT $label cargo test --release --offline -p solid-model --no-fail-fast --test topo_sections --test shell_mitres --test topo_far --test review_dz -- --nocapture
/usr/bin/grep -E "panicked at|^test .* FAILED|^test result" $D/logs/$label.log | head -30
(cd $WT && git checkout -- crates/engine/src && git status --short)
