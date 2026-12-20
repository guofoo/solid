from pathlib import Path as P
import os
w=P(os.environ['W']);d=P(os.environ['D'])
s=(w/'app/src/mass_properties/about.rs').read_text()
s=s[s.index('use solid_engine'):s.index('    // Stage 1 independent sums.')]+''' }
fn main(){
 use std::io::Write;
 let mut out=std::fs::File::create("about.tsv").unwrap();
 writeln!(out,"case\\tbytes\\tvolume\\tarea\\tcentre\\tsize\\tvalue\\tve\\tae\\tce").unwrap();
 let mut test=|name:String,d:Document,id:ItemId|{
 let raw=d.to_json();let doc=Document::from_json(&raw).unwrap();
 let m=MeshEngine::mesh_only().build(&doc.tagged_solid_of(id).unwrap()).unwrap();
 assert!(!m.exact);
 let u=doc.sketch_miss(id);let v=m.shown_volume(u);let a=m.shown_area(u);let (c,e)=m.shown_centre(u);
 let text=|b:solid_engine::Bounded,span| b.readable(span).map(|x|format!("{x:.3}")).unwrap_or("—".into());
 let coords=[0,1,2].map(|i|{let mut axis=[0.;3];axis[i]=1.; text(solid_engine::Bounded{value:c[i],error:e},Some(m.shown_span(axis)))});
 writeln!(out,"{name}\\t{}\\t{}\\t{}\\t{coords:?}\\t{:?}\\t{}\\t{}\\t{}\\t{e}",raw==doc.to_json(),text(v,None),text(a,None),m.shown_size(u).map(|x|text(x,None)),v.value,v.error,a.error).unwrap();
 };
 for round in [false,true]{for k in [1.,2.]{
 for op in [Fillet,Chamfer,Pair,Trio,Side,Bottom,Square]{
 if matches!(op,Side|Bottom|Square)&&(round||k==2.){continue}
 let (doc,id)=Part{round,k}.make(op,true,false,false,2.);
 test(format!("round={round} x{k} {op:?}"),doc,id);
 }
 if k==1.{for op in [Pattern,Mirror,Cut,Hole,Union,Chamfer]{
 let (doc,id)=Part{round,k}.make(op,true,true,false,2.);
 test(format!("round={round} carry {op:?}"),doc,id);
 }}
 }}
 for (name,id)in [("chamfer-large",5),("chamfer-side",5),("fillet-small",5),("together",6),("together",7)]{
 let path=format!("{}/docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-{name}.solid.unchecked",std::env::var("W").unwrap());
 let doc=Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();test(format!("BQ {name}#{id}"),doc,id)
 }
}
'''
for p in [P('main/src/bin'),d/'src/bin']:(p/'about8.rs').write_text(s)
