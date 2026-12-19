cd "$TRIAL" || exit 1
python3 -Bu "$REVIEW/read7.py" "$1" > "$REVIEW/read-$1.out" 2>&1
python3 -Bu "$REVIEW/edit7.py" "$1" > "$REVIEW/edit-$1.out" 2>&1
