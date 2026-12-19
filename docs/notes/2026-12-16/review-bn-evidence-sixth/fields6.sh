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
export PREFIX=bind
timed_review_run fieldhead /usr/bin/python3 -B -u "$R/fields6.py"
export APP="$F/fourthSolid" PREFIX=bindold
timed_review_run fieldprior /usr/bin/python3 -B -u "$R/fields6.py"
export APP="$F/mainSolid" PREFIX=bindbase
timed_review_run fieldmain /usr/bin/python3 -B -u "$R/fields6.py"
