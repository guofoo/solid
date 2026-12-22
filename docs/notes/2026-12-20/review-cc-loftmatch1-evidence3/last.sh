set -e
(cd "$REVIEW"; /usr/bin/python3 last.py)
/usr/bin/python3 "$REVIEW/setup.py" add
trap '/usr/bin/python3 "$REVIEW/setup.py" restore' EXIT
export LONG=yes
for f in 2 7; do
 /bin/mv "$REVIEW/main-E$f.log" "$REVIEW/main-two-$f.log"
 /bin/bash "$REVIEW/probes.sh" main-E$f
 /bin/mv "$REVIEW/main-E$f.log" "$REVIEW/main-more-$f.log"
 /bin/cat "$REVIEW/main-two-$f.log" "$REVIEW/main-more-$f.log" > "$REVIEW/main-E$f.log"
done
