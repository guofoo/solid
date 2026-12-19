. "$R/timer.sh"
cd "$A" || exit 1
export PREFIX=repeat
timed_review_run small /usr/bin/python3 -B -u "$R/number8.py" pilot
export PREFIX=trial
timed_review_run more /usr/bin/python3 -B -u "$R/number8.py" more
