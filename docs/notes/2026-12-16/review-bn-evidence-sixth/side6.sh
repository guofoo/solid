export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
timed_review_run(){
    run_name=$1
    shift
    /bin/date '+%s %T' > "$R/$run_name.times"
    "$@" > "$R/$run_name.out" 2>&1
    answer=$?
    /bin/date "+%s %T $answer" >> "$R/$run_name.times"
    /bin/cat "$R/$run_name.times"
    /usr/bin/grep -E '^(test result:|demos:|error)' "$R/$run_name.out" | /usr/bin/head -10
}
export PREFIX=bn
for group in bars pointer retry keys drag
do
 timed_review_run "$group" /usr/bin/python3 -B -u "$R/checks6.py" "$group"
done
timed_review_run access /usr/bin/python3 -B -u "$R/edges6.py" access
timed_review_run newask /usr/bin/python3 -B -u "$R/edges6.py" open
export PREFIX=real
timed_review_run widths /usr/bin/python3 -B -u "$R/note6.py" bars
