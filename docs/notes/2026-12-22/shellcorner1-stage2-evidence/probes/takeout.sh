#!/bin/sh
# takeout.sh <1|2|3>: put one take-out into ops.rs of the worktree (restore with git checkout)
set -eu
f=/Users/edwardtan/git/solid-new/.worktrees/new/reviewS/vendor/csg_brep_model/src/ops.rs
case "$1" in
1) sed -i '' '916s/(true, false) => ShellRoute::MitredFirst,/(true, false) => ShellRoute::Rolling, \/\/ TAKE-OUT 1/' "$f" ;;
2) sed -i '' '961,964c\
        *k = twin; // TAKE-OUT 2\
        return mitred;
' "$f" ;;
3) sed -i '' '888s/return Ok(ShellRoute::Mitred);/return Ok(ShellRoute::MitredFirst); \/\/ TAKE-OUT 3/' "$f" ;;
esac
cd /Users/edwardtan/git/solid-new/.worktrees/new/reviewS && git diff
