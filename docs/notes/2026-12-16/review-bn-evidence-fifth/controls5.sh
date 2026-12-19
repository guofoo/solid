export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
for build in fourth main
do
 export APP="$R/${build}Solid" PREFIX="${build}new"
 /usr/bin/python3 -B -u "$R/extra5.py" shared > "$R/$PREFIX.out" 2>&1
 /usr/bin/python3 -B -u "$R/taps5.py" short fast > "$R/$PREFIX-taps.out" 2>&1
 /usr/bin/python3 -B -u "$R/wheel5.py" > "$R/$PREFIX-wheel.out" 2>&1
 /usr/bin/python3 -B -u "$R/before5.py" > "$R/$PREFIX-before.out" 2>&1
 /usr/bin/python3 -B -u "$R/name5.py" > "$R/$PREFIX-name.out" 2>&1
 /usr/bin/python3 -B -u "$R/moving5.py" > "$R/$PREFIX-moving.out" 2>&1
 /usr/bin/python3 -B -u "$R/renumber5.py" > "$R/$PREFIX-renumber.out" 2>&1
 /usr/bin/python3 -B -u "$R/free5.py" > "$R/$PREFIX-free.out" 2>&1
 export PREFIX="${build}clear"
 /usr/bin/python3 -B -u "$R/clear5.py" shared > "$R/$PREFIX.out" 2>&1
done
