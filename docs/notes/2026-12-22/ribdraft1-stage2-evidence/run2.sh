#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
export P="$(dirname "$0")"
name=$1
shift
ts=$(date '+%Y-%m-%d %H:%M:%S %Z %s')
/usr/bin/time -p "$@" >"$P/$name.out" 2>"$P/$name.err"
rc=$?
end=$(date +%s)
printf '%s\t%s\t%d\t%d\t%d\t%s\n' "$name" "${ts% *}" "$rc" "$((end-${ts##* }))" "$(wc -l <"$P/$name.out")" "$*" >>"$P/runs2.tsv"
tail -1 "$P/runs2.tsv"
tail -8 "$P/$name.err"
exit "$rc"
