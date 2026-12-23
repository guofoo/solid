set -e
python3 "$S/prepare.py"
bash "$S/run.sh" guardbuild$1 cargo test --release --offline --manifest-path "$D/kernel/Cargo.toml" --lib --no-run
for choice in both inset operation; do
 DROP_GUARD=$choice bash "$S/run.sh" probe_$choice cargo test --release --offline --manifest-path "$D/kernel/Cargo.toml" --lib guard_experiment -- --nocapture
done
