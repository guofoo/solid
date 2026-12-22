source $D/env
dd_run lib cargo test --release --offline -p solid-engine --lib -- every_end_of_a_chamfers a_cut_on_fewer
dd_run engine cargo test --release --offline -p solid-engine --test chamfer_size
dd_run about cargo test --release --offline -p solid-engine --test chamferabout1 fault_1
dd_run model cargo test --release --offline -p solid-model --test chamfer_runs
