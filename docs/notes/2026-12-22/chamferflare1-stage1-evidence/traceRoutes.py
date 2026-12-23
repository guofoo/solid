from pathlib import Path
p=Path(__file__).parent
f=Path('crates/engine/src/mesh_engine.rs')
t=f.read_text();x='        let refused = chamfer_size_refusal(why.as_ref());'
assert t.count(x)==1
f.write_text(t.replace(x,'''        eprintln!("ROUTE {} {}",self.at_size_built,self.as_before_built);
'''+x))
