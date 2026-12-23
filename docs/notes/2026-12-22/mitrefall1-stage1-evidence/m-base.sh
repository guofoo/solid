set -e
bash "$P/mrun.sh" manifest python3 "$P/m-tracked.py"
cat "$P/manifest.out"
cp "$P/m-test.rs" crates/model/tests/mitre_measure.rs
python3 "$P/m-instrument.py"
git add -- crates/engine/src/shell.rs crates/engine/src/mesh_engine.rs crates/engine/src/shell/mitres.rs crates/model/tests/mitre_measure.rs
git commit -m 'Trial baseline: trace cutter exits and compare generated steps with plane integrals'
bash "$P/m-suite.sh" base
