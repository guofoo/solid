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
cd "$D/../law"
for m in opened legacy new; do
 for section in mirror wide original radial;do
  run_measurement "$m-$section" ./target/release/examples/stage2 "$m" "$section"
 done
 run_measurement "$m-moments" ./target/release/examples/radial_measure "$m"
 cp "$D/$m-moments.stdout" "$D/$m-radial.exact"
done
run_measurement rejections "$D/main/target/release/examples/stage2" baseline rejections
run_measurement extra ./target/release/examples/extra law_extra
run_measurement corpus-law ./target/release/examples/law_corpus law_corpus
run_measurement gate-volumes tools/gate/volumes.sh
run_measurement tables python3 "$D/tables.py"
run_measurement verify python3 "$D/verify.py"
date
