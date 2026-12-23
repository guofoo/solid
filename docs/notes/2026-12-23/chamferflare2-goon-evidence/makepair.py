from pathlib import Path
p=Path(__file__).parent
app=Path('app/src/mass_properties/about.rs').read_text()
old=app[app.index('fn flat_pair_trio_picked_edge_only_hand'):app.index('type V3 =')]
s=(p/'loft.rs').read_text().replace('use super::whole_run::{assert_measures, assert_run_cut, flat_pair_trio_whole_run_hand};','use whole_run::flat_pair_trio_whole_run_hand;').replace('../../../../docs','../../../docs')
s=s[:s.index('#[test]')]
s+='''use solid_engine::shown_step;
use std::f64::consts::PI;
mod whole_run {
'''+(p/'whole_run.rs').read_text()+''' }
'''+old+'''
#[test]
fn measure(){
 for (saved,k) in [(false,1.),(false,2.),(true,1.)] {
  for drilled in [false,true] {
   let hole=drilled.then_some(if saved{[3.,3.]}else{[0.,0.]});
   let hand=flat_pair_trio_whole_run_hand(hole,k);
   let old=flat_pair_trio_picked_edge_only_hand(hole,k,true);
   for mode in ["mesh","kernelStock","ordinary"] {
    let (d,id)=part(k,saved,mode!="kernelStock",drilled);
    let mut engine=if mode=="mesh"{MeshEngine::mesh_only()}else{MeshEngine::new()};
    let m=engine.build_within(&d.tagged_solid_of(id).unwrap(),std::time::Duration::from_secs(120)).unwrap();
    let v=m.shown_volume(d.sketch_miss(id));
    let a=m.shown_area(d.sketch_miss(id));
    let x=m.positions.iter().filter(|p| (p[1] as f64).abs()<0.001*k).map(|p|p[0] as f64).fold(f64::NEG_INFINITY,f64::max);
    let values=[old[3],old[5],hand[3],hand[5],m.volume,m.area,v.value,v.error,shown_step(v.error),v.readable(None).unwrap_or(f64::NAN),a.value,a.error,shown_step(a.error),a.readable(None).unwrap_or(f64::NAN),x];
    println!("\\nDATA\\t{saved}\\t{k}\\t{drilled}\\t{mode}\\t{}\\t{}\\t{}",values.map(|x|x.to_string()).join("\\t"),m.exact,m.approximation_reason().unwrap_or("-"));
   }
  }
 }
}
'''
(p/'pairs.rs').write_text(s)
