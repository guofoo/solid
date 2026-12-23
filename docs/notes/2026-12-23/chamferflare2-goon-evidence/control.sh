set -eu
Q=$(dirname "$0")
test -z "$(git status --short)"
git apply "$Q/charge.diff"
code=0
bash "$Q/probe.sh" noCharge equalities || code=$?
git apply -R "$Q/charge.diff"
test -z "$(git status --short)"
test "$code" = 0
python3 "$Q/run.py" fileAudit python3 "$Q/files.py"
