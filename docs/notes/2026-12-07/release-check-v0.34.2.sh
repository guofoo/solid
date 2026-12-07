#!/bin/sh
# The release check of v0.34.2 (decisions N-103, N-179, N-183): alone on the machine, in the
# gate's own worktree, detached at the commit given. Started as a task of the architect's that
# can be stopped; never detached. The same steps as v0.34.1's check
# (docs/notes/2026-12-06/release-check-v0.34.1-tag.txt).
#
#   sh v0.34.2.sh <commit> <name>
set -u
commit=$1
name=$2
R=/Users/edwardtan/git/solid-new
G=$R/.worktrees/gate
S=/private/tmp/claude-501/s/283008210176/scratchpad/gate
L=$S/$name
OUT=$S/$name.out
mkdir -p "$L" || exit 2
fail=0
say() { echo "$*" | tee -a "$OUT"; }
: > "$OUT"

[ -z "$(git -C "$G" status --short)" ] || { say "gate $name: the gate's worktree is not clean"; exit 2; }
git -C "$G" checkout -q --detach "$commit" || { say "gate $name: checkout of $commit failed"; exit 2; }
cd "$G" || exit 2
say "gate $name on $(git rev-parse --short=8 HEAD) start $(date '+%H:%M:%S'), load$(uptime | sed 's/.*load averages*://')"

cargo build --release --offline -p solid -p solid-remote-client > "$L/build.log" 2>&1
rc=$?
say "build rc=$rc at $(date '+%H:%M:%S')"
[ $rc -eq 0 ] || { say "gate $name fail=1 (the build) end $(date '+%H:%M:%S')"; exit 1; }

# Every test compiles, before anything long is run (a merge of two branches that each
# compiled alone can fail here).
cargo test --release --offline --no-run > "$L/tests-build.log" 2>&1
rc=$?
say "tests compile rc=$rc at $(date '+%H:%M:%S')"
[ $rc -eq 0 ] || { say "gate $name fail=1 (the tests do not compile) end $(date '+%H:%M:%S')"; exit 1; }

tools/gate/demos.sh > "$L/demos.log" 2>&1
rc=$?
[ $rc -eq 0 ] || fail=$((fail + 1))
say "demo scripts: $(tail -n 1 "$L/demos.log") (of $(ls demos/*.sh | wc -l | tr -d ' '); rc=$rc) at $(date '+%H:%M:%S')"

sum() { grep '^test result' "$1" | awk -v k="$2" '{for (i = 1; i <= NF; i++) if ($(i + 1) ~ "^" k) s += $i} END {print s + 0}'; }

cargo test --release --offline --no-fail-fast > "$L/tests.log" 2>&1
rc=$?
[ $rc -eq 0 ] || fail=$((fail + 1))
say "tests rc=$rc passed=$(sum "$L/tests.log" passed) failed=$(sum "$L/tests.log" failed) ignored=$(sum "$L/tests.log" ignored) at $(date '+%H:%M:%S')"

p=0
f=0
for i in 1 2 3 4; do
    if tools/gate/demos.sh demos/v0.34.sh > "$L/v0.34-extra-$i.log" 2>&1; then p=$((p + 1)); else f=$((f + 1)); fi
done
[ $f -eq 0 ] || fail=$((fail + 1))
say "extra runs of v0.34: passed=$p failed=$f at $(date '+%H:%M:%S')"

SOLID_SKETCH_COMPARE=1 cargo test --release --offline --no-fail-fast -p solid-model > "$L/compare.log" 2>&1
rc=$?
[ $rc -eq 0 ] || fail=$((fail + 1))
say "solver comparison rc=$rc passed=$(sum "$L/compare.log" passed) failed=$(sum "$L/compare.log" failed) at $(date '+%H:%M:%S')"

tools/gate/volumes.sh > "$L/volumes.log" 2>&1
rc=$?
[ $rc -eq 0 ] || fail=$((fail + 1))
say "volumes rc=$rc: $(grep -m1 '^volumes:' "$L/volumes.log")"

say "left running: $(pgrep -f "$G/target/release/solid" | wc -l | tr -d ' ')"
say "gate $name fail=$fail end $(date '+%H:%M:%S'), load$(uptime | sed 's/.*load averages*://')"
[ $fail -eq 0 ]
