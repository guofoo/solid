s=vendor/csg_brep_model/src/ops/shell_check.rs
k=vendor/csg_brep/src/offset/offset_executive/p2.rs
for mode in plane cyl cone range F K; do
 case "$mode" in
  plane) target=law_v_generated_class_table;;
  cyl) target=law_v_cylinder_class;;
  cone) target=law_v_cone_class;;
  range) target=law_v_cone_refuses_face_range;;
 esac
 if [ "$mode" = K ]; then git show HEAD^:"$k" > "$k"; else python3 "$D/take.py" "$mode" || exit 1; fi
 if [ "$mode" = K ] || [ "$mode" = F ]; then
  bash "$D/run" "out$mode" cargo test --release --offline -p solid-engine --test shelldrop -- --nocapture
 else
  bash "$D/run" "out$mode" cargo test --release --offline -p makepad-csg-brep-model --lib -- "$target" --nocapture
 fi
 git checkout -- "$k" "$s"
 git status --short
done
