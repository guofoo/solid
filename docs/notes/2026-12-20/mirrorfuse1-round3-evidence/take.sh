set -eu
bash "$S/sync.sh"
source "$D/r7/timer"
base="$D";D="$S";cd "$base/head9"
for arm in radial flat edges lookup label sketch;do
 (cd "$OLDPWD"; D="$base" bash "$S/sync.sh")
 filter=extents::
 case "$arm" in
 radial) sed -i '' 's/let joined = mesh.joined_instance(i, name);/let joined = false;/' crates/engine/src/radial_hole.rs;filter=extents::axial;;
 flat) sed -i '' 's/Some(n) if self.joined_instance(i, n) =>/Some(n) if false =>/' crates/engine/src/bindings.rs;filter=extents::centre;;
 edges) sed -i '' 's/if mesh.joined_face(n).is_some()/if false/' crates/engine/src/bindings.rs;filter=extents::losing;;
 lookup) sed -i '' 's/if name.fixed_to.is_empty() || !name.has_complete_copy_mark()/if true || !name.has_complete_copy_mark()/' crates/engine/src/bindings.rs;filter=joined::keep_joins;;
 label) (cd "$OLDPWD"; git show fe5a3058:crates/model/src/document.rs) > crates/model/src/document.rs;filter=joined::deleting;;
 sketch) cp "$OLDPWD/crates/model/src/document.rs" crates/model/src/document.rs;sed -i '' 's/Self::SketchHoles(holes) => todo.push((\&holes.stock, path, None)),/Self::SketchHoles(_) => {},/' crates/engine/src/names/frames.rs
 run_suite out-sketch cargo test --release --offline -p solid-engine --lib -- copy_path_before_sketch_holes
 continue;;
 esac
 run_suite "out-$arm" cargo test --release --offline -p solid-model --test copy_frames -- "$filter"
done
(cd "$OLDPWD"; D="$base" bash "$S/sync.sh")
run_suite restore-engine cargo test --release --offline -p solid-engine --lib -- copy_path_before_sketch_holes
run_suite restore-model cargo test --release --offline -p solid-model --test copy_frames -- extents:: joined::
