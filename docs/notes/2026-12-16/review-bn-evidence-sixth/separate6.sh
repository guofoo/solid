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
export PREFIX=current
export PREFIX=again
timed_review_run separate /usr/bin/python3 -B -u "$R/separate6.py" chain access
export APP="$F/fourthSolid" PREFIX=prior
timed_review_run prior /usr/bin/python3 -B -u "$R/separate6.py" chain access
export APP="$F/mainSolid" PREFIX=plain
timed_review_run plain /usr/bin/python3 -B -u "$R/separate6.py" chain access
