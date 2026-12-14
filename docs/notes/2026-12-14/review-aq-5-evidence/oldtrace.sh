set -eu
source "$(dirname "$0")/env"
q="$V/tag/solid"
mkdir -p "$q"
ln -s "$B/../mp" "$V/tag/mp"
git archive v0.34.3 |tar -x -C "$q"
cd "$q";export CARGO_TARGET_DIR="$q/target"
cargo clean --release --offline
cp "$V/private/crates/model/tests/trace.rs" crates/model/tests/trace.rs
python3 -I - <<'PY'
from pathlib import Path
g=Path('crates/engine/src/part_reference/solve.rs')
g.write_text(g.read_text().replace('        let solved = g.inspect(None).map_err(|err| {','''        eprintln!("SEED {:?} constraints={:?}",g.points,g.constraints);
        let solved = g.inspect(None).map_err(|err| {
            eprintln!("FAIL {:?} {:?}",err.message,err.failing);''').replace('if trial.inspect(None).is_ok()', '''if {let check=trial.inspect(None);eprintln!("DROP {id} {name} {:?}",check.as_ref().map(|r| &r.points).map_err(|e| &e.message));check.is_ok()}'''))
s=Path('crates/engine/src/sketch/solver.rs')
t=s.read_text()
i=t.find('let mut radii = Vec::new();', t.find('let points ='))
if i>0:t=t[:i]+'''eprintln!("SOLVED {:?}",points);
    '''+t[i:]
s.write_text(t)
PY
rrun oldtrace cargo test --release --offline -p solid-model --test trace -- --nocapture
