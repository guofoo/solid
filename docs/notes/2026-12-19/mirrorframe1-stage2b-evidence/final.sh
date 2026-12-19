set -u
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
export MAKEPAD_HIDE_WINDOWS=1
run_suite(){
 local tag=$1
 shift
 local t=$(date +%s)
 local code=0
 date
 echo "running $tag"
 "$@" > "$D/$tag.stdout" 2> "$D/$tag.stderr" || code=$?
 echo "$tag $code $(($(date +%s)-t))" >> "$D/elapsed"
 awk '/^test result:/ {n++;p+=$4;f+=$6;i+=$8}END{print n,"sets",p,"passed",f,"failed",i,"ignored"}' "$D/$tag.stdout"
 tail -3 "$D/$tag.stdout"
 if [ "$code" != 0 ];then tail -15 "$D/$tag.stderr";fi
}
git rev-parse HEAD
run_suite engine cargo test --release --offline -p solid-engine
run_suite app cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: patterns:: finish::
run_suite model cargo test --release --offline -p solid-model --no-fail-fast
run_suite volumes tools/gate/volumes.sh
run_suite demos tools/gate/demos.sh
date;git status --short
