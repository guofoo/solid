#!/bin/sh
set -u
export CARGO_BUILD_JOBS=4
export RUST_TEST_THREADS=4
OUT=/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/r5_40x.log
: > "$OUT"
echo "START $(date) $(uptime)" >> "$OUT"
PASS=0
FAIL=0
i=1
while [ "$i" -le 40 ]; do
    if cargo test --release --offline -p solid-engine --lib -- \
        named_repeated_holes_budget_expiring_before_final_attempt \
        late_truth_runs_a_single_exact_pass \
        build_named_retires_timed_out_worker_without_exact_until >> "$OUT" 2>&1; then
        PASS=$((PASS + 1))
    else
        FAIL=$((FAIL + 1))
        echo "FAIL run $i" >> "$OUT"
    fi
    i=$((i + 1))
done
echo "SUMMARY_R5_40X pass=${PASS}/40 fail=${FAIL} cases=$((PASS * 3))/120" >> "$OUT"
echo "END $(date) $(uptime)" >> "$OUT"
echo "SUMMARY_R5_40X pass=${PASS}/40 fail=${FAIL} cases=$((PASS * 3))/120"
[ "$FAIL" -eq 0 ]
