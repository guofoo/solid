#!/bin/zsh
# usage: run.sh <worktree> <logname> <cmd...>
wt=$1; name=$2; shift 2
L=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dz/logs
cd $wt || exit 99
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
[ -z "$NOLIMIT" ] && ulimit -t 3600
s=$(date +%s); echo "START $(date) in $wt: $*" > $L/$name.log
"$@" >> $L/$name.log 2>&1; rc=$?
e=$(date +%s); echo "END $(date) exit=$rc seconds=$((e-s))" >> $L/$name.log
echo "$name exit=$rc seconds=$((e-s))"
/usr/bin/grep -E '^test result|^END|^START|panicked|FAILED|failed' $L/$name.log | tail -40
