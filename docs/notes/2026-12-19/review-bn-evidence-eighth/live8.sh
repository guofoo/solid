/bin/mkdir "$R/started" || exit 0
. "$R/timer.sh"
cd "$A" || exit 1
export PREFIX=trial
timed_review_run original /usr/bin/python3 -B -u "$R/repro7.py"
timed_review_run cases /usr/bin/python3 -B -u "$R/runwin8.py"
timed_review_run pilot /usr/bin/python3 -B -u "$R/number8.py" pilot
