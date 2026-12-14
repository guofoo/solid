set -eu
source "$(dirname "$0")/env";cd "$V/private"; export CARGO_TARGET_DIR="$V/private/target"
s=crates/engine/src/sketch/solver.rs
g=crates/engine/src/part_reference/solve.rs
trap 'cp "$P/$s" "$s";cp "$P/$g" "$g"' EXIT
python3 -I - "$s" "$g" <<'PY'
from pathlib import Path
import sys
s,g=map(Path,sys.argv[1:])
s.write_text(s.read_text().replace('        Ok(gap <= 8.', '''        if gap < 1e-7 {eprintln!("GAP curve={id} p={p} q={q} gap={gap:?} moved={moved:?} threshold={:?} before={a0:?},{b0:?} after={a:?},{b:?}",zero(p,q));}
        Ok(gap <= 8.'''))
g.write_text(g.read_text().replace('        let solved = g.inspect_at_rest(&self.geometry.points).map_err(|err| {','''        eprintln!("SEED {:?} constraints={:?}",g.points,g.constraints);
        let solved = g.inspect_at_rest(&self.geometry.points).map_err(|err| {
            eprintln!("FAIL {:?} {:?}",err.message,err.failing);''').replace('if trial.inspect_at_rest(&self.geometry.points).is_ok()', '''if {let check=trial.inspect_at_rest(&self.geometry.points);eprintln!("DROP {id} {name} {:?}",check.as_ref().map(|r| &r.points).map_err(|e| &e.message));check.is_ok()}'''))
PY
cat >crates/model/tests/trace.rs <<'RS'
use solid_engine::{Engine,MeshEngine};
use solid_model::Document;
#[test]fn run(){
 let v=std::path::PathBuf::from(std::env::var("V").unwrap());
 for row in std::fs::read_to_string(v.join("traces")).unwrap().lines(){
 let f=v.join("windows").join(row);
 eprintln!("PROBE {row}");
 let d=Document::open(&f).unwrap();
 for s in d.sketches(){
  if let Some(q)=d.sketch_plane_query(s.id){if let Ok(m)=MeshEngine::new().build(&q){println!("POSE {row} {} {:?} {:?}",s.name,m.sketch_error.as_ref().map(|e| &e.message),m.sketch_geometry.as_ref().map(|g| &g.points));}}}
 }}
RS
rrun tngtrace cargo test --release --offline -p solid-model --test trace -- --nocapture
