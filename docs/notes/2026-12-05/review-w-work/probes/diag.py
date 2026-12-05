from pathlib import Path
import os
o=Path(__file__).resolve().parents[1];copy=o/'diag'
def edit(fn,edits):
 p=copy/fn;s=p.read_text()
 for a,b in edits:
  assert s.count(a)==1,(fn,a,s.count(a))
  s=s.replace(a,b)
 p.write_text(s)
edit('crates/engine/src/exact/measure.rs',[
 ('let mut body = Body {','if std::env::var_os("W_FACE").is_some() {eprintln!("ORIGIN {origin:?} size={size}");}\n    let mut body = Body {'),
 ('out.face_areas.push(s.0[0]);','''if std::env::var_os("W_FACE").is_some() {eprintln!("FACEROW {f} cone={:?} outward={outward} sign={sign} high={:?} low={:?} contribution={:?} moved={} residual={}",body.faces[f].cone,high.0,low.0,s.0,out.moved,out.residual);}
                out.face_areas.push(s.0[0]);'''),
 ('body.edges.insert(*e, geom);','''if std::env::var_os("W_TOPO").is_some() {eprintln!("EDGE {e:?} faces={fs:?} seam={seam} tangent={tangent} canonical={exact_kind} spans={:?}->{:?} knots={}",[t0,t1],geom.span,geom.breaks.len());}
        body.edges.insert(*e, geom);'''),
 ('let mut normals = [[0.; 3]; 2];','let mut steps=0u32;\n        let mut normals = [[0.; 3]; 2];'),
 ('for _ in 0..30 {\n            for (i, &f) in e.faces','for _ in 0..30 {\n            steps+=1;\n            for (i, &f) in e.faces'),
 ('if norm(sub(x, c)) > 1e-3 * self.size {','''if steps==30 && std::env::var_os("W_TOPO").is_some(){
            static EXAMPLES:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
            if EXAMPLES.fetch_add(1,std::sync::atomic::Ordering::Relaxed)<12 {eprintln!("NEWTON_LIMIT faces={:?} point={x:?} start={c:?} miss={miss:.8e}",e.faces);}
        }
        if norm(sub(x, c)) > 1e-3 * self.size {''')
])
edit('crates/engine/src/exact/import.rs',[('let (mut body, (volume, area)) = topology::build(k, &g, id, true)?;','let (mut body, (volume, area)) = topology::build(k, &g, id, true)?;\n    eprintln!("SOURCE_FLUX id={id} volume={volume:.15} area={area:.15}");')])
