set -e
sed -e 's/ -> Arc<Mesh>/ -> Result<Arc<Mesh>,solid_engine::BuildError>/' -e 's/\.expect("final Shell build failed")//' -e "s|../../../../tools/gate/hang-seconds|$PWD/tools/gate/hang-seconds|" crates/engine/tests/support/display.rs > "$D/review_cq2_display.rs"
sed '/^fn midspan_y_hits/,$d' "$D/review_cq2_$1.rs" >"$D/review_cq2_prefix.rs"
echo '#[path="review_cq2_display.rs"] mod disp; include!("review_cq2_f.rs");' >>"$D/review_cq2_prefix.rs"
echo "#[path=\"$D/review_cq2_prefix.rs\"] mod review_cq2_f;" > crates/model/tests/review_cq2_f.rs
bash "$D/run" "${2:-$1}_F" cargo test --release --offline -p solid-model --test review_cq2_f -- --nocapture --test-threads=1
