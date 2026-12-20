#!/bin/sh
set -u
export CARGO_BUILD_JOBS=4
export RUST_TEST_THREADS=4
OUT=/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/r4b_40_alone.log
: > "$OUT"
echo "START $(date) $(uptime)" >> "$OUT"
cargo test --release --offline --no-run -p solid-engine --lib --test timeoutmask >> "$OUT" 2>&1 || exit 1
PASS_UNIT=0
FAIL_UNIT=0
PASS_INT=0
FAIL_INT=0
i=1
while [ "$i" -le 40 ]; do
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
echo "SUMMARY_ALONE unit=${PASS_UNIT}/40 fail_unit=${FAIL_UNIT} int=${PASS_INT}/40 fail_int=${FAIL_INT}" >> "$OUT"
echo "END $(date) $(uptime)" >> "$OUT"
echo "SUMMARY_ALONE unit=${PASS_UNIT}/40 fail_unit=${FAIL_UNIT} int=${PASS_INT}/40 fail_int=${FAIL_INT}"
[ "$FAIL_UNIT" -eq 0 ] && [ "$FAIL_INT" -eq 0 ]
