set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
for rev in e787d107 eed457b2; do
 sh probe.sh "$rev" sweep toggle special pockets isolated replay
done
sh probe.sh b963972b isolated toggle
/bin/mv eed457b2/crates/model/examples/cgprobe.rs cgprobe-last.rs
sh suites.sh
python3 -u mutations.py >mutations.txt 2>&1
