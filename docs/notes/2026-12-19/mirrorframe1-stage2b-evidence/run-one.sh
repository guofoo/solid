set -eu
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
run_measurement(){
 local tag="$1"
 shift
 local start=$(date +%s)
 date
 echo "running $tag"
 local code=0
 "$@" > "$D/$tag.stdout" 2> "$D/$tag.stderr" || code=$?
 echo "$tag $code $(($(date +%s)-start))" >> "$D/elapsed"
 if [ "$code" != 0 ]; then tail -30 "$D/$tag.stderr";tail -5 "$D/$tag.stdout";exit "$code";fi
}
