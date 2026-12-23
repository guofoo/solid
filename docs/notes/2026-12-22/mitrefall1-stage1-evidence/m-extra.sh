set -e
cat "$P/m-flush.rs" >> crates/model/tests/mitre_measure.rs
git add -- crates/model/tests/mitre_measure.rs
git commit -m 'Trial diagnostic: integrate exact flush faces before and after Shell'
bash "$P/mrun.sh" flush cargo test --release --offline -p solid-model --test mitre_measure inspect_flush -- --nocapture
bash "$P/m-trial.sh" A 'intersect each moving corner with finite face rings'
