set -eu
python3 "$S/raw.py"
git grep --threads=4 -n -I -F -f "$S/raw-terms" -- . > "$S/raw-all" || [ "$?" -eq 1 ]
wc -l "$S/raw-all";awk -F/ '{n[$1]++}END{for (i in n)print i,n[i]}' "$S/raw-all"
for side in main head;do cp "$S/head9-$side.log" "$S/before-$side.log";done
bash "$S/stage.sh" head9
for side in main head;do cp "$S/head9-$side.log" "$S/after-$side.log";cp "$S/before-$side.log" "$S/head9-$side.log";done
python3 "$S/audit.py" > "$S/results"
cat "$S/results"
