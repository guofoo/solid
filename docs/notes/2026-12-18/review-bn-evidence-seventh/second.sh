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
export PREFIX=seven
for group in actions replay digits save bar other
do
 timed_review_run "window-$group" /usr/bin/python3 -B -u "$R/windows7.py" "$group"
done
timed_review_run extras /usr/bin/python3 -B -u "$R/boundary7.py"
