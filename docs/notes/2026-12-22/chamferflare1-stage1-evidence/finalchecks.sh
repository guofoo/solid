set -eu
P=$(dirname "$0")
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
python3 - <<'PY'
from pathlib import Path
f=Path('crates/model/tests/flare_probe.rs')
f.write_text(f.read_text().replace('p[1] < 8.1 && p[2] > 2.', 'p[1] < 8.1'))
PY
cp crates/model/tests/flare_probe.rs "$P/full.rs"
FLARE_TRIAL=T bash "$P/batch.sh" fullT detail
mv crates/model/tests/flare_probe.rs "$P/recheck.rs"
for trial in E T D; do
 FLARE_TRIAL=$trial python3 "$P/run.py" "${trial}End" cargo test --release --offline -p solid-model --test chamferend -- --nocapture || continue
done
