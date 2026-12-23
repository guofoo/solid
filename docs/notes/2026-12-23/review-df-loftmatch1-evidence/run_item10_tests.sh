#!/bin/sh
set -u
DIR=/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df
export CARGO_BUILD_JOBS=4
export RUST_TEST_THREADS=4

run_one() {
    tag="$1"
    shift
    echo "=== $tag | start=$(date) ==="
    t0=$(/usr/bin/python3 -c 'import time; print(time.monotonic())')
    "$@" >"$DIR/item10_${tag}.log" 2>&1
    st=$?
    dt=$(/usr/bin/python3 -c "import time; print(f'{time.monotonic() - $t0:.2f}')")
    echo "=== $tag | exit=$st | wall=${dt}s ==="
    /usr/bin/grep -E "^test result:|^volumes:|^demos:|^PASS |^FAIL |FAILED" "$DIR/item10_${tag}.log" || true
}

run_one volumes tools/gate/volumes.sh
run_one shell_mitres cargo test --release --offline -p solid-model --test shell_mitres
run_one shell_documents cargo test --release --offline -p solid-model --test shell_documents
run_one shell_walls cargo test --release --offline -p solid-model --test shell_walls
run_one shell_corners cargo test --release --offline -p solid-model --test shell_corners
run_one chamfer_runs cargo test --release --offline -p solid-model --test chamfer_runs
run_one roundtrip cargo test --release --offline -p solid-model --test sketch_file_roundtrip -- every_tracked_part_round_trips --exact
run_one demos tools/gate/demos.sh \
    demos/v0.4.sh demos/v0.6.sh demos/v0.9.sh demos/v0.10.sh \
    demos/v0.14.sh demos/v0.16.sh demos/v0.18.sh demos/v0.21.sh \
    demos/v0.23.sh demos/v0.26.sh demos/v0.27.sh demos/v0.28.sh
echo "=== ALL_ITEM10_DONE | $(date) ==="
