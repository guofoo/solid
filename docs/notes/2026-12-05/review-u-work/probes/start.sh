#!/bin/sh
# start.sh <folder name> <file to copy>  -- hidden window, private data and lock folders
R=/private/tmp/claude-501/s/283008210176/scratchpad/reviewU
d=$R/hand/$1; mkdir -p $d/data $d/locks; cp "$2" $d/doc.solid
case $1 in main*) bin=$R/../main-bin/solid;; *) bin=/Users/edwardtan/git/solid-new/.worktrees/reviewA/target/release/solid;; esac
cd $d && MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=$d/data SOLID_LOCK_DIR=$d/locks $bin --remote $d/doc.solid > $d/app.log 2>&1 &
