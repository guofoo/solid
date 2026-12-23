set -e
file=crates/model/tests/join_readings.rs
test ! -e "$file"
cp "$S/readings.rs" "$file"
file2=crates/model/tests/join_reduction.rs
test ! -e "$file2"
cp "$D/stage2/figures.rs" "$file2"
result=0
bash "$S/run.sh" probe_figures cargo test --release --offline -p solid-model --test join_readings --test join_reduction -- --nocapture || result=$?
mv "$file2" "$S/reduction.rs"
mv "$file" "$S/readings.rs"
test "$result" = 0
SHELL_CORNERS_RECORD="$S/on" bash "$S/run.sh" recorded cargo test --release --offline -p solid-model --test shell_corners
python3 "$S/corners.py"
