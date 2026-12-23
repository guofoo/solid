set -u
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
P=$(dirname "$0")
for trial in E T D; do
 export FLARE_TRIAL=$trial
 python3 "$P/run.py" "${trial}Gate" cargo test --release --offline -p solid-model --test volumes -- --nocapture
done
for trial in E T D; do
 export FLARE_TRIAL=$trial
 python3 "$P/run.py" "${trial}Engine" cargo test --release --offline -p solid-engine --no-fail-fast --test chamfer_size --test chamferabout1 --test finish --test by_hand --test slit_chamfers
done
