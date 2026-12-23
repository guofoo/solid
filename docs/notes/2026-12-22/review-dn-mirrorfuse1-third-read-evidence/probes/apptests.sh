#!/bin/zsh
P=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dn
cd /Users/edwardtan/git/solid-new/.worktrees/new/reviewQ || exit 1
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
run() {
  name=$1; shift
  { date; S=$(date +%s); cargo test --release --offline -p solid --bin solid -- "$@"; echo "exit $? secs $(( $(date +%s)-S ))"; date; } > $P/logs/app-$name.log 2>&1
}
run patterns patterns::
run mass_export mass_properties:: export::
run guards $(/usr/bin/grep -v '^#' $P/notes/app-source-guards.txt)
