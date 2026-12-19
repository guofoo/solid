export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
name=$1; shift
start=$(date +%s)
"$@" >"$P/$name.out" 2>&1
code=$?
echo "$name $code $(($(date +%s)-start))s $*" >>"$P/times"
tail -8 "$P/$name.out"
exit $code
