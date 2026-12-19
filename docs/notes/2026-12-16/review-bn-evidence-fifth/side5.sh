export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
export PREFIX=control
APP="$F/mainSolid" /usr/bin/python3 -B -u "$R/before5.py" > "$R/control-before.out" 2>&1
APP="$F/mainSolid" /usr/bin/python3 -B -u "$R/wheel5.py" > "$R/control-wheel.out" 2>&1
export PREFIX=rows
/usr/bin/python3 -B -u "$R/rows5.py" > "$R/rows.out" 2>&1
export PREFIX=clear
/usr/bin/python3 -B -u "$R/clear5.py" shared > "$R/clear.out" 2>&1
export PREFIX=plain
APP="$F/mainSolid" /usr/bin/python3 -B -u "$R/clear5.py" shared > "$R/plain.out" 2>&1
