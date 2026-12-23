#![allow(unused)]
use solid_engine::*;
use solid_model::{CombineMode,Document,ItemId,LooseCurve,Shape,ShapeKind,SketchPoint::At};
use std::time::Duration;
#[path="../../engine/tests/shell_flat/stocks.rs"]
mod stocks;
fn probe(key:String,solid:Solid,mesh:bool){
 eprintln!("CASE\t{key}");
 let mut e=if mesh {MeshEngine::mesh_only()}else{MeshEngine::new()};
 match e.build_within(&solid,Duration::from_secs(120)){
 Ok(m)=>eprintln!("OUT\t{} {}",if m.exact{"exact"}else{"tri"},m.volume),
 Err(e)=>eprintln!("OUT\t{}",e.message)
 }
}
#[test] fn pockets(){
 for (w,t) in [(32.,2.),(28.,3.5)]{
        let mut d1 = Document::new();
        let b1 = d1.add(ShapeKind::Box);
        d1.set_shape(b1, Shape::Box { width: 40., height: 20., depth: 40. });
        d1.set_position(b1, [0., 10., 0.]);
        let b2 = d1.add(ShapeKind::Box);
        d1.set_shape(b2, Shape::Box { width: w, height: 12., depth: w });
        d1.set_position(b2, [0., 16., 0.]);
        let _cut = d1.combine(CombineMode::Cut, &[b1, b2]).unwrap();

 let id=d1.shell(_cut,t,Some(FacePick{point:[18.,20.,0.],normal:[0.,1.,0.]})).unwrap();
 probe(format!("Pocket width {w} wall {t}"),d1.tagged_solid_of(id).unwrap(),false);
 }
}
