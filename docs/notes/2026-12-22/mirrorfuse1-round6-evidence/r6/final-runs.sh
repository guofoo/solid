#!/bin/zsh
# The final runs, one at a time, each with its start, exit, counts and seconds.
W=/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ
P=/private/tmp/claude-501/s/283008210176/scratchpad/opus/mirrorfuse1-r5/r6
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cd $W
echo "head $(git rev-parse --short HEAD)"
run() {
  local name=$1; shift
  local st=$(date +%T) s=$(date +%s)
  "$@" > $P/final-$name.log 2>&1
  local e=$?
  echo "$name start $st exit $e secs $(( $(date +%s)-s ))"
  /usr/bin/grep -E "^test result|passed, |^demos|volumes" $P/final-$name.log | sed 's/^/    /'
}
run model-tests cargo test --release --offline -p solid-model --test copy_frames --test copykept --test copywords --test hole_copies --test removealone1 --test repeatin1 --test repeattoggle1
run model-roundtrip cargo test --release --offline -p solid-model --test sketch_file_roundtrip every_tracked_part_round_trips
run class-table cargo test --release --offline -p solid-model --test copy_frames class::a_later_cut -- --nocapture
run engine-whole cargo test --release --offline -p solid-engine
run volumes tools/gate/volumes.sh
n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]')
echo "app test runs on the machine before the app run: $n"
if [ $n -le 1 ]; then
  run app-tests cargo test --release --offline -p solid --bin solid -- patterns:: mass_properties:: export:: $(/usr/bin/grep -v '^#' /private/tmp/claude-501/s/283008210176/scratchpad/opus/mirrorfuse1-r5/notes/app-source-guards.txt)
else
  echo "app-tests not started: $n runs of the app's tests on the machine"
fi
echo "final runs done $(date +%T)"
