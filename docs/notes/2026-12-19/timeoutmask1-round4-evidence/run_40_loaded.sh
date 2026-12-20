#!/bin/sh
set -u
export CARGO_BUILD_JOBS=4
export RUST_TEST_THREADS=4
OUT=/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/r4b_40_loaded.log
: > "$OUT"
echo "START $(date) $(uptime)" >> "$OUT"
cargo test --release --offline --no-run -p solid-engine --lib --test timeoutmask --test exact --test finish --test shell_round --test facet_table >> "$OUT" 2>&1 || exit 1
cargo test --release --offline -p solid-engine --test facet_table > /private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/r4b_load1.log 2>&1 &
P1=$!
cargo test --release --offline -p solid-engine --test shell_round > /private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/r4b_load2.log 2>&1 &
P2=$!
cargo test --release --offline -p solid-engine --test exact > /private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/r4b_load3.log 2>&1 &
P3=$!
cargo test --release --offline -p solid-engine --test finish > /private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/r4b_load4.log 2>&1 &
P4=$!
PASS_UNIT=0
FAIL_UNIT=0
PASS_INT=0
FAIL_INT=0
i=1
while [ "$i" -le 40 ]; do
    if [ $((i % 10)) -eq 1 ]; then
        echo "LOAD_SAMPLE run=$i $(date) $(uptime)" >> "$OUT"
    fi
    if cargo test --release --offline -p solid-engine --lib -- late_after_attempt late_exact_answers_table >> "$OUT" 2>&1; then
        PASS_UNIT=$((PASS_UNIT + 1))
    else
        FAIL_UNIT=$((FAIL_UNIT + 1))
        echo "FAIL unit run $i" >> "$OUT"
    fi
    if cargo test --release --offline -p solid-engine --test timeoutmask >> "$OUT" 2>&1; then
        PASS_INT=$((PASS_INT + 1))
    else
        FAIL_INT=$((FAIL_INT + 1))
        echo "FAIL int run $i" >> "$OUT"
    fi
    i=$((i + 1))
done
echo "AFTER_40 $(date) $(uptime)" >> "$OUT"
wait "$P1"; E1=$?
wait "$P2"; E2=$?
wait "$P3"; E3=$?
wait "$P4"; E4=$?
echo "LOADERS_EXIT e1=$E1 e2=$E2 e3=$E3 e4=$E4" >> "$OUT"
echo "SUMMARY_LOADED unit=${PASS_UNIT}/40 fail_unit=${FAIL_UNIT} int=${PASS_INT}/40 fail_int=${FAIL_INT} loaders=${E1},${E2},${E3},${E4}" >> "$OUT"
echo "END $(date) $(uptime)" >> "$OUT"
echo "SUMMARY_LOADED unit=${PASS_UNIT}/40 fail_unit=${FAIL_UNIT} int=${PASS_INT}/40 fail_int=${FAIL_INT} loaders=${E1},${E2},${E3},${E4}"
[ "$FAIL_UNIT" -eq 0 ] && [ "$FAIL_INT" -eq 0 ]
