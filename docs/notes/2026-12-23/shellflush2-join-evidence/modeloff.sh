set -e
file=vendor/csg_brep/src/kernel.rs
cp "$file" "$S/kernel.before"
python3 "$D/stage2/off.py" vendor/csg_brep
result=0
SHELL_CORNERS_RECORD="$S/off" bash "$S/run.sh" model_off cargo test --release --offline -p solid-model --no-fail-fast --test shell_flush --test shell_mitres --test shell_corners || result=$?
cp "$S/kernel.before" "$file"
git diff --exit-code -- "$file"
exit $result
