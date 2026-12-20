run_review_check(){
name=$1
shift
start=$(/bin/date +%s)
/bin/date >> "$REVIEW/times"
if [ "$name" = volumes ]; then tools/gate/volumes.sh; else command cargo "$@"; fi > "$REVIEW/$name.log" 2>&1
result=$?
echo "$name exit $result $(($(/bin/date +%s)-start)) seconds" >> "$REVIEW/times"
/bin/date >> "$REVIEW/times"
}
run_review_check engine test --release --offline -p solid-engine --no-fail-fast
run_review_check model test --release --offline -p solid-model --test loft_grids --test loftnames --test loftsides --test loftcopies --test sweep_loft_draft
run_review_check corpus test --release --offline -p solid-model -- every_tracked_part_round_trips every_part_builds_to_the_recorded_table_of_volumes
run_review_check volumes
