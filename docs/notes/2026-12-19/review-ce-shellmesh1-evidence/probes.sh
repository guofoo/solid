set -eu
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
root=$PWD
D=$(dirname "$0")
cd "$D"
for who in ${REVIEW_ROUTES:-main head}; do
 start=$(date +%s)
 cargo build --release --offline --manifest-path "${who}probe/Cargo.toml" > "$who.compile" 2>&1 || { tail -45 "$who.compile";exit 1; }
 echo "$who compile $(($(date +%s)-start))" >> probe-times
 for probe in "$@"; do
 start=$(date +%s)
 arg=$who
 if [ "$probe" = scan ] && [ "$who" = head ]; then arg=$root; fi
 "./${who}probe/target/release/ce$who" "$probe" "$arg" > "$who.$probe" 2>"$who.$probe.err" || { tail -10 "$who.$probe.err";exit 1; }
 echo "$who $probe $(($(date +%s)-start))" >>probe-times
 done
done
cat probe-times
