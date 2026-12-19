export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
PREFIX=again /usr/bin/python3 -B -u "$R/extra5.py" mixed > "$R/again.out" 2>&1
PREFIX=also APP="$F/mainSolid" /usr/bin/python3 -B -u "$R/extra5.py" mixed > "$R/also.out" 2>&1
PREFIX=rename /usr/bin/python3 -B -u "$R/name5.py" > "$R/rename.out" 2>&1
PREFIX=renamebase APP="$F/mainSolid" /usr/bin/python3 -B -u "$R/name5.py" > "$R/renamebase.out" 2>&1
