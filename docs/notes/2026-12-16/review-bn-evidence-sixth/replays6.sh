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
export PREFIX=six
timed_review_run fourth /usr/bin/python3 -B -u "$R/replay5.py"
timed_review_run wheel /usr/bin/python3 -B -u "$R/wheel5.py"
timed_review_run still /usr/bin/python3 -B -u "$R/still5.py"
timed_review_run moving /usr/bin/python3 -B -u "$R/renumber5.py"
timed_review_run taps /usr/bin/python3 -B -u "$R/taps5.py" short fast
timed_review_run before /usr/bin/python3 -B -u "$R/before5.py"
timed_review_run shared /usr/bin/python3 -B -u "$R/gestures5.py" shared
timed_review_run free /usr/bin/python3 -B -u "$R/free5.py"
