export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
for rev in 8ad485e5 bad73086; do
 sh ./reread.sh "$rev" measured2 law track
 sh ./reread.sh "$rev" seedhole sidecheck
done
for rev in 8ad485e5 bad73086; do
 sh ./reread.sh "$rev" corpus
done
