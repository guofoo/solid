import os
from pathlib import Path
r,n,d=[Path(os.environ[k]) for k in ('R','N','D')]
s=(r/'zz_r5_probe.rs.keep').read_text()
def part(x,y):return s[s.index(x):s.index(y,s.index(x)+1)]
o=part('use solid_engine','use std::io')+'use std::time::Duration;\n'+part('fn path(', '#[test]')+part('fn bodies()', '#[test]')
o+=part('fn margin_of','                match still(&s)').replace('out(&format!','println!(').replace(')); continue',' ); continue')
o+='''
                let key=format!("MARGIN {name} {how} {r}");
                match still(&s) {
                  Ok(m)=>record(&key,&m,0.,v0),
                  Err(e)=>println!("ERR\\t{key}\\t{}",e.message),
                }
            }
        }
    }
}
fn record(key:&str,m:&Mesh,miss:f64,v0:f64) {
 let v=m.shown_volume(miss); let a=m.shown_area(miss); let (c,e)=m.shown_centre(miss);
 let [lo,hi]=m.exact_bounds.unwrap_or(m.facet_bounds);
 let reach=lo.into_iter().chain(hi).map(f64::abs).fold(0.,f64::max);
 let size=(0..3).map(|k| (hi[k]-lo[k]).powi(2)).sum::<f64>().sqrt();
 let width=(0..3).map(|k| hi[k]-lo[k]).fold(0.,f64::max);
 let standing=m.shown_size(0.)[0].error/2.;
 println!("REC\\t{key}\\t{}\\t{v0}\\t{}\\t{}\\t{}\\t{reach}\\t{size}\\t{width}\\t{standing}\\t{}\\t{:.3}\\t{}\\t{}\\t{}\\t{e}\\t{:?}\\t{:?}",m.exact,v.value,v.error,m.area,shown_step(v.error),v.shown(),shown_step(a.error),shown_step(e),a.shown(),c,c.map(|x|rounded_within(x,e)));
}
fn build_line(key:&str,solid:&Solid,miss:f64){
 for (en,engine) in [("new",MeshEngine::new as fn()->MeshEngine),("mesh", MeshEngine::mesh_only)] {
  let k=format!("{key} en={en}");
  match engine().build_within(solid, Duration::from_secs(120)) {
   Ok(m)=>record(&k,&m,miss,0.),
   Err(e)=>println!("ERR\\t{k}\\t{}",e.message),
  }
 }
}
'''
o+=part('fn part(', '#[test]\nfn revolve_doc').replace('#[test]','')
o+='''
fn main(){
 let what=std::env::args().nth(1).unwrap();
 std::thread::Builder::new().stack_size(64<<20).spawn(move||{
 if what=="full" {for k in 0..9 {margin_of(k)}}
 if what!="dh" {sweep();near();}
 }).unwrap().join().unwrap();
 if what=="full" || what=="dh" || what=="allcost" {dh::run();}
}
mod dh {
'''
o+=(n/'dh/probe2.rs').read_text().replace('fn main()', 'pub fn run()').replace('0..4 {','0..3 {').replace('let v_b = m.shown_volume(0.);','super::record(&format!("DH {}",c.id),&m,0.,c.ref_vol);let v_b = m.shown_volume(0.);')
o+='\n}\n'
(d/'probe6/probe.rs').write_text(o)
