. "$P/more.sh"
root="$PWD"
command python3 "$P/alias-setup.py"
(cd "$P/br" && run_logged alias cargo test --release --offline -p solid-engine --lib alias_rails -- --nocapture)
/bin/cp crates/engine/src/exact/import.rs "$P/br/crates/engine/src/exact/import.rs"
/bin/sh "$P/side.sh" base ""
command python3 "$P/take.py" restore
run_logged volumes tools/gate/volumes.sh
(cd "$P/main" && run_logged buildMain cargo build --offline --release -p solid -p solid-remote-client)
(cd "$P/main" && run_logged mainCyl cargo test --release --offline -p makepad-csg-brep-model --test cb -- cylinders --nocapture)
for mode in b c mixed; do
 command python3 "$P/take.py" "$mode"
 (cd "$P/br" && run_logged "$mode" cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast --lib --test chamfer_size -- chamfer_verdict_tests chamfer_size bumped_sweep real_convex varying_angle cone_rims flat_faces narrow_60 box_three)
 if [ "$mode" != mixed ]; then (cd "$P/br" && run_logged "$mode-engine" cargo test --release --offline -p solid-engine --test chamfer_size); fi
 if [ "$mode" = c ]; then /bin/sh "$P/side.sh" off unknown; fi
done
command python3 "$P/take.py" restore
/bin/cp "$N/chamfersize1-stage1-evidence/probes/chamfersize1_scan.rs" "$P/br/crates/model/tests/cb_scan.rs"
export CHAMFER_FILES_LIST="$P/files" CHAMFER_OUT_DIR="$P"
(cd "$P/br" && run_logged scan cargo test --release --offline -p solid-model --test cb_scan -- --nocapture)
/usr/bin/cmp "$P/stage2-strip" "$P/all_chamfers.tsv"
