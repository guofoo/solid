set -eu
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
Q=$(dirname "$0")
for label in reach check envelope;do
 test -z "$(git status --short)"
 case "$label" in
 reach) set -- -p solid-model --test chamfer_flare four_point_trapezoid;;
 check) set -- -p solid-engine --lib losing_any_one;;
 envelope) set -- -p solid-model --test chamfer_flare named_plate_with_hole_first;;
 esac
 git apply "$Q/$label.diff"
 code=0
 python3 "$Q/run.py" "latest${label}Out" cargo test --release --offline "$@" || code=$?
 git apply -R "$Q/$label.diff"
 test -z "$(git status --short)"
 test "$code" = 101
 grep 'panicked at' "$Q/latest${label}Out.out"
 python3 "$Q/run.py" "latest${label}In" cargo test --release --offline "$@"
done
