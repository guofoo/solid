import os
from pathlib import Path
s=Path(os.environ['S'])
old=(s/'notes/dd2/width3.rs').read_text()
probe=(s/'notes/read3/probe.rs').read_text()
src=old[:old.index('fn flush')]+'''
fn show(name:&str,out:Result<Arc<Mesh>,solid_engine::BuildError>,truth:f64){
 match out{Ok(m)=>{let v=m.shown_volume(0.);let why=m.approximation_reason().unwrap_or("-");
 let r=if m.exact{"exact"}else if why.contains("built as before"){"L3"}else if !m.finish_runs.is_empty(){"L2"}else{"L4"};
 eprintln!("ENDROW\\t{name}\\t{r}\\t{truth}\\t{}\\t{}\\t{}\\t{:?}\\t{}\\t{why}",v.value,v.error,m.volume,v.readable(None),m.chamfer_unmeasured);},
 Err(e)=>eprintln!("ENDROW\\t{name}\\tfailed\\t{truth}\\t-\\t-\\t-\\t-\\t-\\t{}",e.message)}
}
'''+old[old.index('#[test]fn widths'):old.index(' if s==1.5&&!curved')].replace('#[test]','').replace('show(&format!("stock','eprintln!("BEGIN {w}");show(&format!("stock').replace(' let built1',' eprintln!("BEGIN {w}");let built1')+'''
 if s==1.5&&!curved{let r=Document::from_json(&doc.to_json()).unwrap();eprintln!("BEGIN {w}");show(&format!("reopen {name}"),built(&r,c),truth);}
 }}}
}
fn band(file:&str){
 for line in std::fs::read_to_string(file).unwrap().lines(){
 let v:Vec<_>=line.split_whitespace().map(|x|x.parse::<f64>().unwrap()).collect();
 let (a,curved,h,l,w,s)=(v[0],v[1]>0.,v[2],v[3],v[4],v[5]);
'''+probe[probe.index(' let b=(180.-a)'):probe.index(' let lab=')].replace('20.', 'l').replace('200.', 'h')+'''
 let m=built(&d,ex).unwrap();
 let p=[l,0.,h/2.];let ix=m.edge_at(p).unwrap();
 let c=d.chamfer(ex,s,vec![p]).unwrap();
 d.set_pick_names(c,vec![m.edge_name_at(ix as usize,p)]);
 let t=stock-h/2.*s.min(w).powi(2)*b.sin();
 eprintln!("BEGIN {w}");show(line,built(&d,c),t);
 }}
fn main(){
 let arg=std::env::args().nth(1).unwrap();
 if arg=="parts" {
 for path in std::fs::read_to_string(format!("{}/parts",std::env::var("S").unwrap())).unwrap().lines(){
 let d=match Document::open(std::path::Path::new(path)){Ok(d)=>d,Err(e)=>{eprintln!("OPEN {path} {e}");continue}};
 for item in d.roots().iter().filter(|i|i.is_body()){
 eprintln!("BEGIN -");show(&format!("{path} #{}",item.id),built(&d,item.id),-1.);
 }
 }
 }else if arg=="width"{widths()}else{band(&arg)}
}
'''
(s/'chamferfit.rs').write_text(src)
