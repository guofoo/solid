set -eu
source "$(dirname "$0")/env"
for side in private tag/solid;do
 cd "$V/$side";export CARGO_TARGET_DIR="$PWD/target"
 dest=crates/model/tests/relanswer.rs
 sed -e 's/println!("INPUT {i} {row}");/println!("INPUT {i} {row}");use solid_engine::{Engine,MeshEngine};for s in d.sketches(){if let Some(q)=d.sketch_plane_query(s.id){if let Ok(m)=MeshEngine::new().build(\&q){println!("POSE {row} {} {:?} {:?}",s.name,m.sketch_error.as_ref().map(|e| \&e.message),m.sketch_geometry.as_ref().map(|g| \&g.points));}}}/' -e '/for item in d.sketches()/d' "$V/relanswer.rs" >"$dest"
 rrun "tops-${side%%/*}" cargo test --release --offline -p solid-model --test relanswer -- --nocapture || :
done
cp "$V/fullinputs" "$V/relinputs"
