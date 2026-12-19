export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
label="$1"; shift
started=$(date +%s)
"$@" > "../$label.txt" 2>&1
result=$?
echo "$label $result $(($(date +%s)-started))" >> ../times
tail -6 "../$label.txt"
exit "$result"
