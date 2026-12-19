from pathlib import Path
p=Path('review.rs')
s=p.read_text().replace('let r=engine.build(s).map(|m|stats(&m,center,detail))','''let r=engine.build_within(s,std::time::Duration::from_secs(15)).map(|m|{
 let v=m.shown_volume(0.);let a=m.shown_area(0.);
 format!("{}\\t{}\\t{}\\t{}\\t{}",stats(&m,center,detail),v.shown(),shown_step(v.error),a.shown(),shown_step(a.error))
 })''')
s=s.replace('fn main(){', '''fn stress(){
 for k in [1.,4000.,100000.,500000.,1000000.,1500000.,2000000.,2500000.,3000000.,4000000.,5000000.]{
 let b=[20.*k,24.*k,12.*k];let c=[0.,12.*k,0.];
 for t in [0.05,0.057,0.075,0.1,0.125,0.15,0.2,0.25]{
 for (id,f) in [("23",&[3,2][..]),("123",&[3,2,1]),("13",&[3,1]),("135",&[1,3,5]),("01235",&[0,1,2,3,5]),("015",&[0,1,5])]{
 let s=shell(loft(b[0],b[1],b[2],0.,false),t,picks(b,c,f));
 let r=MeshEngine::mesh_only().build(&s).map(|m|stats(&m,c,true)).unwrap_or_else(|e|format!("ERR\\t{}",e.message));
 println!("mask{id}K{k}T{t}\\tpreview\\t{r}");
 }}}
}
fn main(){''').replace('{"matrix"=>matrix()', '{"stress"=>stress(),"matrix"=>matrix()')
p.write_text(s)
