set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
rev=$1; shift
export OUT=$PWD/results-$rev
mkdir -p "$OUT" "$rev/crates/model/examples"
cp reread.rs "$rev/crates/model/examples/cgprobe.rs"
sed -i '' 's|include!("|include!("../../../../|g;s|include_str!("|include_str!("../../../../|g' "$rev/crates/model/examples/cgprobe.rs"
cd "$rev"
sh ../run.sh "probe-$rev-$1" cargo run --offline --release -p solid-model --example cgprobe -- "$@"
