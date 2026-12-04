from pathlib import Path
import os,re
out=Path(os.environ["O"])/"probes2"
base=Path('crates/model/tests')
def fixture(file,name):
    t=(base/(file+'.rs')).read_text()
    i=t.index('fn '+name+'(')
    return t[i:t.index('\n}',i)+2]
def begin(file,name,stop):
    return fixture(file,name).split('{\n',1)[1].split(stop)[0]
def imports(file):
    t=(base/(file+'.rs')).read_text()
    return t[:t.find('\nfn ')].split('#[track_caller]')[0].replace('//!','//')
def module(label,header,funcs,cases):
    return 'mod '+label+' {\nuse super::cycle;\n'+header+'\n'+'\n'.join(funcs)+'\n'+'\n'.join('#[test]\nfn '+k+'(){\n'+v+'\n}' for k,v in cases.items())+'\n}\n'
def funcs(f,ns): return [fixture(f,n) for n in ns.split()]
s='''
#[path="support/temp_place.rs"] mod temp_place;
use solid_model::Document;
use std::collections::HashSet;
fn cycle(doc:&mut Document,ids:&[u64],code:&str,post:impl FnOnce(&Document)){
    let tmp=temp_place::TempPlace::new("review-i2");
    let path=tmp.join("part.solid");doc.save(&path).unwrap();
    let before=std::fs::read(&path).unwrap();
    let plan=doc.delete_plan(ids,&HashSet::new()).unwrap();
    println!("{code}: asks={} {} | {} | alone={:?} rows={:?}",plan.asks(),plan.question(),plan.confirm_label(),plan.alone_label(),plan.rows);
    let got=if plan.asks(){doc.delete_planned(&plan).map(|(_,m)|m)}else{doc.delete_rows(ids,&HashSet::new()).map(|(_,m,_)|m)};
    println!("{code}: result={got:?}; survivors={:?}",doc.items().iter().map(|i|(i.id,i.name.as_str())).collect::<Vec<_>>());
    if got.is_ok(){doc.save(&path).unwrap();println!("{code}: reopen={:?}",Document::open(&path).map(|d|d.items().len()));
        post(doc);assert!(doc.undo());doc.save(&path).unwrap();println!("{code}: undo bytes={}",before==std::fs::read(&path).unwrap());}
}
'''
f='plane_projections'
basecase=begin(f,'two_parts_can_drive_one_base_sketch_and_a_removed_edge_reports_its_name','    let serialized')
s+=module('projections',imports(f),funcs(f,'projected close reaches at line dimension_to box_at'),{
'base_and_ref':'''for refplane in [false,true]{\n'''+basecase.replace('let s = doc.add_sketch(Plane::Xy);','''let s = if refplane{ let rp=doc.add_reference_plane(solid_model::ReferencePlane{support:solid_model::PlaneSupport::Base(Plane::Xy),offset:0.},vec![]).unwrap();doc.add_sketch_on_plane(rp).unwrap()}else{doc.add_sketch(Plane::Xy)};''')+'''cycle(&mut doc,&[a],if refplane{"REF"}else{"BASE"},|_|{}); }''',
'copied_edge':begin(f,'the_mirrored_copy_keeps_its_reference_and_rollback_can_hide_it','    doc.set_shape(stock')+'''cycle(&mut doc,&[mirror],"COPY",|d|{if d.item(s).is_some(){println!("COPY still there: {:?}", projected(d,s,&mut engine).sketch_error);}});'''})
f='round_part_dimensions'
s+=module('round_dimension',imports(f),funcs(f,'query attach dimension xy near two_holes'),{'round':begin(f,'the_far_rim_is_named_and_losing_it_keeps_the_sketch_where_it_was','    let authored')+' cycle(&mut doc,&[first],"RIM",|_|{});'})
f='lasting_faces'
s+=module('divided','use super::Document;use solid_engine::{Engine,MeshEngine};',[],{'joined':begin(f,'the_designers_fin_sketch_follows_the_rejoined_top_through_save_undo_and_suppression','    let mut check')+'''cycle(&mut doc,&[8],"DIVIDED",|d|{if d.item(sk).is_some(){let m=engine.build(&d.sketch_plane_query(sk).unwrap()).unwrap();println!("DIVIDED frame={:?} error={:?}",m.sketch_frame,m.sketch_error);}});'''})
f='replace_reference_parts'
s+=module('fixed','use solid_model::{Document,ShapeKind,Shape,FixedFace,CombineMode};use solid_engine::{Plane,Outline,MeshEngine,Engine};',funcs(f,'scene attach sketch_on_plate'),{'fixed':'''for mode in 0..3{
let (mut d,plate,_)=scene();let mut e=MeshEngine::new();let sk=sketch_on_plate(&mut d,&mut e,plate,true);
d.sketch_add(sk,Outline::Circle{center:[8.,0.],radius:3.}).unwrap();
if mode==1{d.extrude_on_body(CombineMode::Union,plate,sk,3.).unwrap();} else if mode==2 {d.set_separate_body(sk,true);d.extrude(sk,3.).unwrap();}
cycle(&mut d,&[plate],&format!("FIXED-{mode}"),|d|{if d.item(sk).is_some(){println!("orphan stock={:?} sketch plane={:?}",d.sketch_stock(sk),d.sketch_plane_query(sk));}});
}'''})
f='cylinder_holes'
t=(base/(f+'.rs')).read_text()
s+=module('cylinder',t[:t.index('fn build')].replace('//!','//')+'use solid_engine::Engine;' ,funcs(f,'build cylinder pick'),{'maker_end':'''for end in [false,true]{let mut doc=Document::new();let c=cylinder(&mut doc,12.,40.);let mut engine=MeshEngine::new();
let source=if end {let tool=doc.add(ShapeKind::Box);doc.set_shape(tool,Shape::Box{width:40.,height:10.,depth:40.});doc.set_position(tool,[0.,-19.,0.]);doc.combine(solid_model::CombineMode::Cut,&[c,tool]).unwrap()}else{c};
let stock=build(&mut engine,&doc,source);let p=pick(&stock,[12.,-5.,0.],[1.,0.,0.]);let h=doc.hole_on_cylinder(source,p,2.).unwrap();
println!("GUIDE before {:?}",doc.cylinder_hole_guide(h,&stock).unwrap().rays);
cycle(&mut doc,&[source],if end{"CYLEND"}else{"CYLMAKER"},|d|{if d.item(h).is_some(){let stock=build(&mut engine,d,c); println!("GUIDE after {:?} body={:?}",d.cylinder_hole_guide(h,&stock).map(|g|g.rays),engine.build(&d.tagged_solid_of(h).unwrap()).map(|m|m.volume));}});
}'''})
s+=module('intersect','use solid_model::{Document,ShapeKind,CombineMode};',[],{'placed_tool':'''let mut d=Document::new();let a=d.add(ShapeKind::Box);let t=d.add(ShapeKind::Cylinder);d.set_position(t,[2.,0.,0.]);let i=d.combine(CombineMode::Intersect,&[a,t]).unwrap();d.set_position(i,[50.,0.,0.]);
println!("INTERSECT tool before={:?}",d.world_matrix(t));cycle(&mut d,&[a],"INTERSECT",|d|println!("INTERSECT tool after={:?} visible={}",d.world_matrix(t),d.item(t).unwrap().visible));'''})
(out/'review_i2_delete.rs').write_text(s)
(base/'review_i2_delete.rs').write_text(s)

