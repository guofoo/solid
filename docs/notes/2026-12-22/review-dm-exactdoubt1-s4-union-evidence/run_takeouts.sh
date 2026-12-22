#!/bin/sh
set -u
export CARGO_BUILD_JOBS=4
export RUST_TEST_THREADS=4
OUT="/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dm/takeouts"
CODEX="/private/tmp/claude-501/s/283008210176/scratchpad/codex/exactdoubt1"
DM="/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dm"
mkdir -p "$OUT"

run_one() {
    name="$1"
    patch_file="$2"
    shift 2
    echo "=== TAKEOUT: $name ==="
    git apply "$patch_file" || { echo "git apply failed for $name"; exit 1; }
    start_red="$(date)"
    t0=$(date +%s)
    cargo test --release --offline "$@" > "$OUT/${name}_red.log" 2>&1
    rc_red=$?
    dt_red=$(( $(date +%s) - t0 ))
    echo "RED|$name|$start_red|exit=$rc_red|sec=$dt_red"
    /usr/bin/grep -E "panicked at|test result:|FAILED" "$OUT/${name}_red.log" | head -n 10

    git checkout -- crates/engine/src/digits.rs crates/engine/src/mesh_engine.rs
    st="$(git status --short)"
    if [ -n "$st" ]; then
        echo "DIRTY after restore: $st"
        exit 1
    fi

    start_green="$(date)"
    t0=$(date +%s)
    cargo test --release --offline "$@" > "$OUT/${name}_green.log" 2>&1
    rc_green=$?
    dt_green=$(( $(date +%s) - t0 ))
    echo "GREEN|$name|$start_green|exit=$rc_green|sec=$dt_green"
    /usr/bin/grep -E "test result:" "$OUT/${name}_green.log"
}

run_one "1_reach"    "$CODEX/reach7.patch"    -p solid-engine --test crossing_bores -- flat_stock_is_written
run_one "2_factor1"  "$CODEX/factor7.patch"   -p solid-engine --test crossing_bores -- flat_stock_is_written
run_one "3_centre"   "$CODEX/centre7.patch"   -p solid-engine --lib -- digits::tests
run_one "4_standing" "$CODEX/standing7.patch" -p solid-model  --test shell_documents -- a_moved_exact_body_pays_for_its_move_and_not_for_its_size
run_one "5_link2"    "$DM/link2_only.patch"   -p solid-model  --test chamfer_runs -- a_chamfer_on_a_stock_mirrored
run_one "6_link3"    "$DM/link3_only.patch"   -p solid-model  --test chamfer_runs -- a_chamfer_on_a_stock_mirrored

echo "ALL 6 TAKEOUTS DONE. git status:"
git status --short
