set -e
export AUTHOR=$AUTHOR/r3
cd "$REVIEW"
ulimit -t 1800
for n in main head;do /bin/cp "$n-D.log" "$n.log";done
for n in firsttable boundary report_tables compare tables walls checkties chord;do
 printf 'BEGIN %s\n' "$n"
 /usr/bin/python3 -u "$n.py" > "$n.txt"
done
/usr/bin/python3 -u distance.py head-steep0.1.tri head-steep1.tri head-steep25.tri > distances
