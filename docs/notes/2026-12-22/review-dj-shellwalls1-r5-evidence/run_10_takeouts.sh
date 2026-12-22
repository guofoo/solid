#!/bin/zsh
set -u
OUT=/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/out/takeouts
mkdir -p "$OUT"
export CARGO_BUILD_JOBS=4
export RUST_TEST_THREADS=4

run_one() {
    local name="$1"
    shift
    local log="$OUT/${name}.log"
    echo "=== TAKEOUT $name ==="
    python3 /private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/takeout_apply.py apply "$name" || return 1
    local start_d
    start_d=$(date)
    local t0=$(date +%s)
    "$@" > "$log" 2>&1
    local rc=$?
    local t1=$(date +%s)
    python3 /private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/takeout_apply.py restore "$name" || return 1
    local st
    st=$(git -C /Users/edwardtan/git/solid-new/.worktrees/new/reviewQ status --short)
    local panic_line
    panic_line=$(/usr/bin/grep -A 2 'panicked at' "$log" | head -n 3 | tr '\n' ' ')
    local res_line
    res_line=$(/usr/bin/grep 'test result:' "$log" | tail -n 1)
    echo "TAKEOUT=$name START='$start_d' EXIT=$rc ELAPSED=$((t1-t0))s STATUS='$st' RESULT='$res_line' PANIC='$panic_line'"
}

run_one pattern cargo test --release --offline -p solid-model --test shell_documents round_trips::bodies_patterned_out_and_back_are_written_within_their_step
run_one stock_frame cargo test --release --offline -p solid-model --test shell_documents round_trips::bodies_taken_to_the_stock_frame_and_back_are_written_within_their_step
run_one exact_size cargo test --release --offline -p solid-model --test shell_documents moves::a_moved_exact_body_pays_for_its_move_and_not_for_its_size
run_one exact_path cargo test --release --offline -p solid-model --test shell_documents moves::a_moved_exact_body_pays_for_its_move_and_not_for_its_size
run_one size_f32 cargo test --release --offline -p solid-engine --test shell_flat places::shells_at_the_edge_of_the_refusal_on_the_mesh_route_scale_1
run_one exact_moved cargo test --release --offline -p solid-model --test shell_documents moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land
run_one mirror cargo test --release --offline -p solid-model --test shell_documents moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land
run_one moved_all cargo test --release --offline -p solid-model --test shell_documents moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land
run_one join_noise cargo test --release --offline -p solid-model --test shell_documents moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land
run_one cells cargo test --release --offline -p solid-engine --test shell_flat places::flat_shells_at_every_scale_and_place_are_written_within_their_step
