set -eu
Q=$(dirname "$0")
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
test "$(git rev-parse --short HEAD)" = 3727961e
test -z "$(git status --short)"
cp "$Q"/{loft,whole_run}.rs crates/model/tests/chamfer_flare/
python3 - <<'PY'
from pathlib import Path
p=Path('crates/model/tests/chamfer_flare/main.rs')
s=p.read_text().replace('mod stock;','mod stock;\nmod loft;\nmod whole_run;')
p.write_text(s)
PY
python3 "$Q/run.py" modelFirst cargo test --release --offline -p solid-model --test chamfer_flare pair_and_trio -- --nocapture
