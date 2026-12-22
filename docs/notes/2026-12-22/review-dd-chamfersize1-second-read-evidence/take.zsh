source $D/env
for z in "$@";do
 git diff --exit-code || exit 1
 python3 $D/take.py $z || exit 2
 git diff >$D/$z.diff
 case $z in
 T1) args=(-p solid-model --test chamfer_runs -- --exact loft_runs_round_a_fillet_are_cut_whole_at_size);;
 T2) args=(-p solid-engine --lib a_cut_on_fewer);;
 T3|T7) args=(-p solid-model --test chamfer_runs the_reviewers_rows_and_a_hole_after);;
 T4) args=(-p solid-model --test chamfer_runs steep_loft_runs_are);;
 T5) args=(-p solid-model --test chamfer_runs a_mirror_and_a_pattern);;
 T6) args=(-p solid-model --test chamfer_runs properties_say);;
 T8) args=(-p solid-engine --test chamfer_size returning_trim);;
 N*) args=(-p solid-engine --lib every_end_of_a_chamfers);;
 L3) args=(-p solid-engine --test chamfer_size fillet_tangent_chain);;
 esac
 dd_run $z cargo test --offline --release "${args[@]}"
 if [[ $z = L3 ]];then dd_run L3b cargo test --offline --release -p solid-engine --test chamferabout1 fault_1;fi
 python3 $D/take.py $z restore || exit 3
 git diff --exit-code || exit 4
 grep -A1 'panicked at' $D/$z.log|cut -c1-175
done
