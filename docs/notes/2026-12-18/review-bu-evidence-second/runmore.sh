export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
for label in new prior main; do
 case $label in
 new) PROGRAM=$SECOND/scan;;
 prior) PROGRAM=$REVIEW/scan;;
 main) PROGRAM=$REVIEW/oldscan-base;;
 esac
 bash "$SECOND/timed.sh" "$label-shells" "$PROGRAM" < "$SECOND/extra-corpus"
done
