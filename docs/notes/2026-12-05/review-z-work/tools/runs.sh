#!/bin/sh
Z=/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ
cd /Users/edwardtan/git/solid-new/.worktrees/reviewB || exit 1
export CARGO_BUILD_JOBS=6
echo "model start $(date)"
SOLID_SKETCH_COMPARE=1 cargo test --release --offline -p solid-model --no-fail-fast > $Z/run-model.log 2>&1; echo "model exit $? $(date)"
cargo test --release --offline -p solid-engine --no-fail-fast > $Z/run-engine.log 2>&1; echo "engine exit $? $(date)"
cargo test --release --offline -p solid --no-fail-fast > $Z/run-app.log 2>&1; echo "app exit $? $(date)"
tools/gate/volumes.sh > $Z/run-volumes.log 2>&1; echo "volumes exit $? $(date)"
tools/gate/demos.sh > $Z/run-demos.log 2>&1; echo "demos exit $? $(date)"
