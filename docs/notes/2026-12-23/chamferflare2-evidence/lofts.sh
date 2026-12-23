set -eu
Q=$(dirname "$0")
test -z "$(git status --short)"
git apply -R "$Q/replayloft.diff"
code=0
python3 "$Q/run.py" origloft cargo test --release --offline -p solid-model --test chamfer_runs -- --nocapture || code=$?
git apply "$Q/replayloft.diff"
test -z "$(git status --short)"
exit "$code"
