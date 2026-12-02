use solid_engine::{Constraint::*, Curve, Outline, Plane, Segment, P2};
use solid_model::{Document, ItemId, LooseCurve, SketchPoint::At, SketchRowDirection::*};
use std::f64::consts::PI;

fn part() -> (Document,ItemId) {
    let mut d=Document::new();
    let s=d.add_sketch(Plane::Xy);
    (d,s)
}
fn drawing(d:&Document,s:ItemId)->&solid_model::Sketch {
    let solid_model::Kind::Sketch(sk)=&d.item(s).unwrap().kind else { panic!() };
    sk
}
fn xy(d:&Document,s:ItemId,p:u32) -> P2 {
    d.sketch_geometry(s).unwrap().points.into_iter().find(|(id,_)|*id==p).unwrap().1
}
fn entity(d:&Document,s:ItemId,c:u32) -> Curve {
    d.sketch_geometry(s).unwrap().curves.into_iter().find(|(id,_)|*id==c).unwrap().1
}
fn outline(d:&mut Document,s:ItemId,o:Outline) -> Vec<u32> {
    let id=d.try_sketch_add(s,o).unwrap();
    drawing(&d,s).outlines.iter().find(|(k,_)|*k==id).unwrap().1.clone()
}
fn circle(d:&mut Document,s:ItemId,center:P2,radius:f64) -> u32 {
    outline(d,s,Outline::Circle {center,radius})[0]
}
fn line(d:&mut Document,s:ItemId,a:P2,b:P2) -> u32 {
    d.sketch_add_path(s,a,&[Segment::Line {to:b}],&[]).unwrap()[0]
}
fn guide(d:&mut Document,s:ItemId,a:P2,b:P2) -> u32 {
    let c=d.sketch_add_curve(s,LooseCurve::Line {a:At(a),b:At(b)}).unwrap();
    let (a,b)=entity(d,s,c).ends().unwrap();
    d.sketch_constrain_many(s,&[Fix(a),Fix(b)]).unwrap();
    c
}
fn near(a:f64,b:f64){assert!((a-b).abs()<1e-5,"{a} vs {b}");}
fn point_near(a:P2,b:P2){near(a[0],b[0]);near(a[1],b[1]);}
fn roundtrip(d:&Document) {
    let opened=Document::from_json(&d.to_json()).unwrap();
    assert_eq!(opened.to_json(),d.to_json());
}
fn history(d:&mut Document,before:&[solid_model::Item],name:&str){
    let after=d.items().to_vec();
    assert_eq!(d.undo_description().as_deref(),Some(name));
    assert!(d.undo());assert_eq!(d.items(),before);
    assert_eq!(d.redo_description().as_deref(),Some(name));
    assert!(d.redo());assert_eq!(d.items(),after);
}

#[test]
fn diameter_is_a_driver_and_a_legacy_radius_stays_a_radius() {
    let (mut d,s)=part();
    let a=circle(&mut d,s,[1.,2.],5.);
    let b=circle(&mut d,s,[22.,3.],2.);
    let legacy=d.sketch_constrain(s,Radius(b,2.)).unwrap();
    let legacy_file=d.to_json();
    let before=d.items().to_vec();
    let dim=d.sketch_constrain(s,Diameter(a,10.)).unwrap();
    history(&mut d,&before,"Diameter");
    d.sketch_set_dimension(s,dim,30.).unwrap();
    assert!(matches!(entity(&d,s,a),Curve::Circle{radius,..} if (radius-15.).abs()<1e-6));
    let revision=d.revision();
    assert!(d.sketch_constrain(s,Radius(a,9.)).is_err());
    assert!(d.sketch_set_dimension(s,dim,-1.).is_err());
    assert_eq!(d.revision(),revision);
    roundtrip(&d);
    let old=Document::from_json(&legacy_file).unwrap();
    assert_eq!(old.sketch_constraint_name(s,legacy).unwrap(),"Radius 1 = 2 mm");
    assert_eq!(old.to_json(),legacy_file);
}

#[test]
fn centre_rectangle_preserves_its_centre_on_width_height_and_field_edits() {
    for center in [[0.,0.],[17.,-9.]] {
        let (mut d,s)=part();
        let before=d.items().to_vec();
        let id=d.sketch_centre_rectangle(s,center,[100.,70.],None,true,&[]).unwrap();
        history(&mut d,&before,"Centre Rectangle");
        for (edge,initial,new) in [(1,100.,120.),(2,70.,85.)] {
            let dim=d.sketch_constrain(s,Length(edge,initial)).unwrap();
            d.sketch_set_dimension(s,dim,new).unwrap();
            point_near(xy(&d,s,1),center);
            let bounds=d.sketch_outline(s,id).unwrap().bounds();
            point_near(std::array::from_fn(|j|(bounds[0][j]+bounds[1][j])/2.),center);
        }
        roundtrip(&d);
    }
    let (mut d,s)=part();
    let pin=circle(&mut d,s,[12.,13.],2.);
    let shared=entity(&d,s,pin).center().unwrap();
    let o=d.sketch_centre_rectangle(s,[12.,13.],[4.,7.],Some(shared),false,&[]).unwrap();
    assert!(d.sketch_set(s,o,Outline::Rect{center:[12.,13.],size:[11.,6.]}));
    point_near(xy(&d,s,shared),[12.,13.]);
    assert_eq!(d.sketch_geometry(s).unwrap().points.len(),5);
}

#[test]
fn midpoint_on_a_sloped_line_works_in_a_regular_sketch_and_rejects_a_round() {
    let (mut d,s)=part();
    let c=circle(&mut d,s,[1.,1.],1.);
    let p=entity(&d,s,c).center().unwrap();
    let l=guide(&mut d,s,[0.,0.],[12.,8.]);
    let before=d.items().to_vec();
    d.sketch_constrain(s,Midpoint(p,l)).unwrap();
    point_near(xy(&d,s,p),[6.,4.]);
    history(&mut d,&before,"Midpoint");
    assert!(d.sketch_constrain(s,Midpoint(p,c)).is_err());
}

#[test]
fn two_mirrors_produce_four_bosses_that_follow_a_move_and_diameter_edit() {
    let (mut d,s)=part();
    let c=circle(&mut d,s,[12.,7.],2.);
    let x=guide(&mut d,s,[0.,-20.],[0.,20.]);
    let y=guide(&mut d,s,[-20.,0.],[20.,0.]);
    let before=d.items().to_vec();
    let other=d.sketch_mirror(s,&[c],x).unwrap()[0];
    history(&mut d,&before,"Sketch Mirror");
    let lower=d.sketch_mirror(s,&[c,other],y).unwrap();
    let p=entity(&d,s,c).center().unwrap();
    d.sketch_move_point(s,p,[15.,8.]).unwrap();
    d.sketch_constrain(s,Diameter(c,6.)).unwrap();
    for (k,at) in [c,other,lower[0],lower[1]].into_iter().zip([[15.,8.],[-15.,8.],[15.,-8.],[-15.,-8.]]) {
        let Curve::Circle{center,radius}=entity(&d,s,k) else {panic!()};
        point_near(xy(&d,s,center),at); near(radius,3.);
    }
    assert!(d.sketch_mirror(s,&[c],c).is_err());
    roundtrip(&d);
}

#[test]
fn a_mirrored_half_chain_shares_its_axis_endpoints_and_flips_its_arc() {
    let (mut d,s)=part();
    let axis=guide(&mut d,s,[0.,-30.],[0.,30.]);
    let original=d.sketch_add_path(s,[0.,-10.],&[Segment::Line {to:[8.,-4.]},
        Segment::Arc {through:[12.,2.],to:[8.,8.]},Segment::Line{to:[0.,10.]}],&[]).unwrap();
    let mirror=d.sketch_mirror(s,&original,axis).unwrap();
    assert_eq!(mirror.len(),3);
    assert_eq!(d.profile_of(s).unwrap().outlines.len(),1);
    assert_eq!(drawing(&d,s).outline_marks(),(vec![],vec![]));
    roundtrip(&d);
}

#[test]
fn patterned_slots_share_each_instances_ends_and_follow_the_seed() {
    let (mut d,s)=part();
    let o=d.sketch_slot(s,[0.,0.],[10.,0.],2.).unwrap();
    let edges=drawing(&d,s).outlines.iter().find(|(k,_)|*k==o).unwrap().1.clone();
    let before=d.items().to_vec();
    let copies=d.sketch_row(s,&edges,5,8.,Y).unwrap();
    assert_eq!(copies.len(),16);
    history(&mut d,&before,"Sketch Row");
    assert_eq!(d.profile_of(s).unwrap().outlines.len(),5);
    let dim=d.sketch_constrain(s,Radius(edges[1],1.)).unwrap();
    d.sketch_set_dimension(s,dim,1.5).unwrap();
    for k in std::iter::once(edges[1]).chain(copies.iter().skip(1).step_by(4).copied()) {
        let Curve::Arc {center,start,..}=entity(&d,s,k) else {panic!()};
        let (a,b)=(xy(&d,s,start),xy(&d,s,center));
        near((a[0]-b[0]).hypot(a[1]-b[1]),1.5);
    }
    roundtrip(&d);
}

#[test]
fn row_directions_and_even_and_odd_rings_use_the_picked_geometry() {
    for direction in [X,Y,Line(2)] {
        let (mut d,s)=part();
        let c=circle(&mut d,s,[2.,3.],1.);
        let axis=guide(&mut d,s,[0.,0.],[3.,4.]);
        assert_eq!(axis,2);
        let copy=d.sketch_row(s,&[c],2,-10.,direction).unwrap()[0];
        let expected=match direction {X=>[-8.,3.], Y=>[2.,-7.],Line(_)=>[-4.,-5.]};
        point_near(xy(&d,s,entity(&d,s,copy).center().unwrap()),expected);
        roundtrip(&d);
        assert!(d.sketch_row(s,&[c],1,10.,X).is_err());
        assert!(d.sketch_row(s,&[c],3,0.,X).is_err());
    }
    for n in [2,3,4,5] {
        let (mut d,s)=part();
        let base=circle(&mut d,s,[12.,0.],1.);
        let axis=guide(&mut d,s,[0.,0.],[0.,1.]);
        let p=entity(&d,s,axis).ends().unwrap().0;
        let copies=d.sketch_ring(s,&[base],n,p).unwrap();
        d.sketch_move_point(s,1,[16.,0.]).unwrap();
        for (i,id) in copies.into_iter().enumerate() {
            let (sin,cos)=(2.*PI*(i+1) as f64/n as f64).sin_cos();
            point_near(xy(&d,s,entity(&d,s,id).center().unwrap()),[16.*cos,16.*sin]);
        }
        roundtrip(&d);
    }
}

#[test]
fn trim_builds_the_keyhole_in_either_order_and_preserves_the_larger_piece() {
    for circle_first in [true,false] {
        let (mut d,s)=part();
        let c=circle(&mut d,s,[0.,0.],10.);
        let edges=outline(&mut d,s,Outline::Rect{center:[14.,0.],size:[12.,24.]});
        let left=edges[3];
        let cut=if circle_first {(c,[10.,0.])} else {(left,[8.,0.])};
        let before=d.items().to_vec();
        d.sketch_trim(s,cut.0,cut.1).unwrap();
        history(&mut d,&before,"Trim");
        let second=if circle_first {left} else {
            d.sketch_geometry(s).unwrap().curves.iter().find(|(id,curve)| *id!=c && matches!(curve,Curve::Arc{..})).unwrap().0
        };
        d.sketch_trim(s,second,if circle_first {[8.,0.]} else {[10.,0.]}).unwrap();
        assert!(matches!(entity(&d,s,c),Curve::Arc{..}));
        assert_eq!(drawing(&d,s).outline_marks(),(vec![],vec![]));
        let f=d.extrude(s,10.).unwrap();
        let area=100.*PI+288.-(100.*0.8_f64.acos()-48.);
        near(d.volume_of(f).unwrap(),area*10.);
        roundtrip(&d);
    }
}

#[test]
fn trim_reports_lost_drivers_refuses_tangencies_and_splits_multiple_lines() {
    let (mut d,s)=part();
    let base=line(&mut d,s,[0.,0.],[30.,0.]);
    let cut1=line(&mut d,s,[5.,-2.],[5.,2.]);
    let cut2=line(&mut d,s,[20.,-3.],[20.,3.]);
    d.sketch_constrain_many(s,&[Length(base,30.),Horizontal(base),Vertical(cut1),Vertical(cut2)]).unwrap();
    let result=d.sketch_trim(s,base,[10.,0.]).unwrap();
    assert!(result.contains("1 dimension and 0 relations"),"{result}");
    let (a,b)=entity(&d,s,base).ends().unwrap();
    point_near(xy(&d,s,a),[20.,0.]);point_near(xy(&d,s,b),[30.,0.]);
    roundtrip(&d);
    let (mut d,s)=part();
    let c=circle(&mut d,s,[0.,0.],10.);
    line(&mut d,s,[-20.,10.],[20.,10.]);
    let before=d.to_json();
    assert!(d.sketch_trim(s,c,[5.,8.]).is_err());
    assert_eq!(before,d.to_json());
}
