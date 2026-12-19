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
export PREFIX=head
timed_review_run separate /usr/bin/python3 -B -u "$R/separate6.py" chain access
timed_review_run fields /usr/bin/python3 -B -u "$R/fields6.py"
timed_review_run before /usr/bin/python3 -B -u "$R/before5.py"
timed_review_run wheel /usr/bin/python3 -B -u "$R/wheel5.py"
timed_review_run retry /usr/bin/python3 -B -u "$R/checks6.py" retry drag
timed_review_run fourth /usr/bin/python3 -B -u "$R/replay5.py"
timed_review_run shared /usr/bin/python3 -B -u "$R/gestures5.py" shared
timed_review_run free /usr/bin/python3 -B -u "$R/free5.py"
export PREFIX=old APP="$F/fourthSolid"
timed_review_run oldshared /usr/bin/python3 -B -u "$R/gestures5.py" shared
timed_review_run oldfree /usr/bin/python3 -B -u "$R/free5.py"
export PREFIX=base APP="$F/mainSolid"
timed_review_run mainshared /usr/bin/python3 -B -u "$R/gestures5.py" shared
timed_review_run mainfree /usr/bin/python3 -B -u "$R/free5.py"
