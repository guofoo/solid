set -e
for rev in 8ad485e5 bad73086; do
export OUT=$PWD/results-$rev
mkdir -p "$OUT" "$rev/crates/model/examples"
cp replay2.rs "$rev/crates/model/examples/compare2.rs"
(cd "$rev" && sh ../run.sh "second-agy-$rev" cargo run --release --offline -p solid-model --example compare2)
done
