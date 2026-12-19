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
timed_review_run chain /usr/bin/python3 -B -u "$R/chain6.py" both all
timed_review_run more /usr/bin/python3 -B -u "$R/more6.py" drop redirect rows line
export APP="$F/mainSolid" PREFIX=base
timed_review_run mainchain /usr/bin/python3 -B -u "$R/chain6.py"
timed_review_run maincheck /usr/bin/python3 -B -u "$R/more6.py" redirect rows line
timed_review_run mainshared /usr/bin/python3 -B -u "$R/gestures5.py" shared
timed_review_run mainfree /usr/bin/python3 -B -u "$R/free5.py"
export APP="$F/fourthSolid" PREFIX=old
timed_review_run oldcheck /usr/bin/python3 -B -u "$R/more6.py" line
timed_review_run oldshared /usr/bin/python3 -B -u "$R/gestures5.py" shared
timed_review_run oldfree /usr/bin/python3 -B -u "$R/free5.py"
