set -e
cd "$REVIEW/copy"
source_file=crates/engine/src/sections.rs
function run_private_review {
name=$1
shift
start=$(/bin/date +%s)
/bin/date >> "$REVIEW/private.times"
result=0
command cargo "$@" > "$REVIEW/$name.log" 2>&1 || result=$?
echo "$name exit $result $(($(/bin/date +%s)-start)) seconds" >> "$REVIEW/private.times"
/bin/date >> "$REVIEW/private.times"
/usr/bin/tail -4 "$REVIEW/$name.log"
}
case "$1" in
main)
/bin/cp "$REVIEW/main.rs" "$source_file"
run_private_review mainbuild build --release --offline -p solid -p solid-remote-client
export LABEL=main
run_private_review main run --release --offline -p solid-model --example review
;;
branch)
/bin/cp "$REVIEW/new.rs" "$source_file"
export LABEL=branch
run_private_review branch run --release --offline -p solid-model --example review
;;
grid)
export LOFTMATCH_GRID_OUT="$REVIEW/grid.tsv" LOFTMATCH_STRIDE=1
run_private_review grid test --release --offline -p solid-model --test review_grid -- --nocapture
;;
out)
for mode in old tie cuts; do
case "$mode" in
old) /usr/bin/sed 's/let both = straight/let both = false \&\& straight/' "$REVIEW/new.rs" > "$source_file";;
tie) /usr/bin/sed 's/turn(k) > turn(best)/turn(k) < turn(best)/' "$REVIEW/new.rs" > "$source_file";;
cuts) /usr/bin/sed 's/if joins.iter().all(Option::is_none) {/if !joins.is_empty() {/' "$REVIEW/new.rs" > "$source_file";;
esac
/usr/bin/diff -u "$REVIEW/new.rs" "$source_file" > "$REVIEW/$mode.diff" || :
run_private_review "$mode" test --release --offline -p solid-engine --test loft_joining --no-fail-fast
if [ "$mode" = tie ];then run_private_review tieunit test --release --offline -p solid-engine --lib a_tie_between_two_shifts_goes_counter_clockwise;fi
done
/bin/cp "$REVIEW/new.rs" "$source_file"
;;
esac
