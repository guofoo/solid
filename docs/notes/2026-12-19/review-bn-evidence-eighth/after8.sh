. "$R/timer.sh"
cd "$A" || exit 1
/usr/bin/python3 -B -u "$R/isolated8.py" noowner sixth norecord norecord2 numbers1 menu entrysave bysize > "$R/isolated.out" 2>&1
/bin/cat "$R/isolated.out" | /usr/bin/cut -c1-120
cd "$D/isolated/eightmain" || exit 1
timed_review_run mainbuild cargo build --release --offline -p solid -p solid-remote-client
export PREFIX=main
timed_review_run mainrepro /usr/bin/python3 -B -u "$R/repro7.py"
timed_review_run mainnums /usr/bin/python3 -B -u "$R/number8.py" repro
timed_review_run mainplace /usr/bin/python3 -B -u "$R/place8.py"
timed_review_run mainside /usr/bin/python3 -B -u "$R/extra8.py"
timed_review_run mainempty /usr/bin/python3 -B -u "$R/nothing8.py"
timed_review_run mainalternate /usr/bin/python3 -B -u "$R/alternate8.py"
