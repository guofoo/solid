#[path="support/temp_place.rs"] mod temp_place;
use std::f64::consts::PI;
use solid_engine::{Plane,Outline,Segment,MeshEngine};
use solid_model::{Document,ItemId,Shape,ShapeKind,CombineMode,ExtrusionEnd};
fn box_at(d:&mut Document, size:[f64;3], at:[f64;3])->ItemId{
    let i=d.add(ShapeKind::Box);
    d.set_shape(i,Shape::Box{width:size[0],height:size[1],depth:size[2]});d.set_position(i,at);i
}
fn vol(d:&Document,id:ItemId,want:f64){
    let m=MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(),std::time::Duration::from_secs(120)).unwrap();
    println!("{id} exact {} volume {:.10} want {:.10} reason {:?}",m.exact,m.volume,want,m.approximation_reason());
    assert!(m.exact && (m.volume-want).abs()<0.0005)
}
fn cut(d:&mut Document,stock:ItemId,sk:ItemId,h:f64)->ItemId{
    let (c,_)=d.extrude_on_body(CombineMode::Cut,stock,sk,h).unwrap();
    d.set_extrusion_end(c,ExtrusionEnd::UpToNext,None).unwrap();c
}
#[test]fn fillet_tangent(){
    let mut d=Document::new();
    let plate=box_at(&mut d,[20.,16.,6.],[0.,0.,3.]);
    let f=d.fillet(plate,2.,vec![[10.,0.,3.]]).unwrap();
    let back=box_at(&mut d,[20.,16.,2.],[0.,0.,16.]);
    let bridge=box_at(&mut d,[2.,2.,9.],[-6.,0.,10.5]);
    let s=d.combine(CombineMode::Union,&[f,back,bridge]).unwrap();
    let total=20.*16.*8.+36.-16.*(4.-PI);
    vol(&d,s,total);
    let sk=d.add_sketch(Plane::Xy);
    d.try_sketch_add(sk,Outline::Rect{center:[8.,0.],size:[2.,2.]}).unwrap();
    let c=cut(&mut d,s,sk,1.);
    vol(&d,c,total-(20.+3f64.sqrt()+2.*PI/3.));
}
#[test]fn cone_and_revolved_seam(){
    for slope in [0.,0.2]{
        let mut d=Document::new();
        let sk=d.add_sketch(Plane::Xy);
        let rb=5.+10.*slope;
        d.try_sketch_add(sk,Outline::Path{start:[5.,0.],segments:vec![Segment::Line{to:[12.,0.]},Segment::Line{to:[12.,10.]},Segment::Line{to:[rb,10.]}]}).unwrap();
        let stock=d.revolve(sk,360.).unwrap();
        let total=PI*10.*(144.-(25.+5.*rb+rb*rb)/3.);
        vol(&d,stock,total);
        let sk=d.add_sketch_placed(Plane::Yz,[20.,5.,0.],[0.;3]).unwrap();
        d.try_sketch_add(sk,Outline::Rect{center:[0.;2],size:[1.,2.]}).unwrap();
        // y in [4,6], z in [-.5,.5]. Integral of sqrt(R²-z²) in z is the circular strip.
        let strip=|r:f64| 0.5*(r*r-0.25).sqrt()+r*r*(0.5/r).asin();
        let n=1000;
        let mut removed=0.;
        for i in 0..=n{
            let y=4.+2.*(i as f64)/(n as f64);
            let w=if i==0||i==n{1.}else if i%2==1{4.}else{2.};
            removed+=w*(strip(12.)-strip(5.+slope*y))*2./(n as f64)/3.;
        }
        let (c,_)=d.extrude_on_body(CombineMode::Cut,stock,sk,-20.).unwrap();
        println!("blind slope {slope}");vol(&d,c,total-removed);
        d.set_extrusion_end(c,ExtrusionEnd::UpToNext,None).unwrap();
        println!("next slope {slope}");vol(&d,c,total-removed);
    }
}
#[test]fn stale_owner_removes_successors_live_file(){
    let parent=temp_place::TempPlace::new("review-i-owners");
    let first=temp_place::TempPlace::inside(&parent,"same");
    std::fs::remove_dir(first.path()).unwrap();
    let second=temp_place::TempPlace::inside(&parent,"same");
    std::fs::write(second.join("result"),"second test").unwrap();
    assert_eq!(first.path(),second.path());
    drop(first);
    assert!(second.join("result").is_file(),"dropping first removed second test's live result");
}
#[test]fn row_name_edges(){
    let mut doc=Document::new();let a=doc.add(ShapeKind::Box);let b=doc.add(ShapeKind::Box);
    assert!(doc.rename_row(b," Box 1 ").is_err());
    assert!(doc.rename_row(b,"box 1").is_ok());
    doc.rename_row(b,"Part 1").unwrap();
    assert_eq!(doc.part_name(a).unwrap(),doc.item(b).unwrap().name);
    let x=doc.duplicate(&[a])[0];let y=doc.duplicate(&[a])[0];
    println!("duplicate {} / {}",doc.item(x).unwrap().name,doc.item(y).unwrap().name);
    assert_ne!(doc.item(x).unwrap().name,doc.item(y).unwrap().name);
}
#[test]fn independently_sum_the_approximate_union_facets(){
    let mut d=Document::new();let stock=d.add(ShapeKind::Box);let sphere=d.add(ShapeKind::Sphere);
    d.set_position(stock,[0.;3]);d.set_shape(sphere,Shape::Sphere{radius:12.});d.set_position(sphere,[3.3,7.1,1.7]);
    let root=d.combine(CombineMode::Union,&[stock,sphere]).unwrap();
    let m=MeshEngine::new().build_within(&d.tagged_solid_of(root).unwrap(),std::time::Duration::from_secs(120)).unwrap();
    assert!(!m.exact);
    let cross=|a:[f64;3],b:[f64;3]|[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
    let mut vol=0.;let mut area=0.;let mut first=[0.;3];
    for i in m.indices.chunks_exact(3){
        let [a,b,c]=[i[0],i[1],i[2]].map(|k|m.positions[k as usize].map(f64::from));let bc=cross(b,c);
        let v=(a[0]*bc[0]+a[1]*bc[1]+a[2]*bc[2])/6.;vol+=v;
        let n=cross(std::array::from_fn(|j|b[j]-a[j]),std::array::from_fn(|j|c[j]-a[j]));area+=n[0].hypot(n[1]).hypot(n[2])/2.;
        for j in 0..3{first[j]+=v*(a[j]+b[j]+c[j])/4.;}
    }
    let centre=first.map(|x|x/vol);println!("independent facet sums V {vol} A {area} C {centre:?}; mesh {} {} {:?}",m.volume,m.area,m.centre);
    assert!((vol-m.volume).abs()<0.05 && (area-m.area).abs()<0.05);
    assert!(centre.iter().zip(m.centre).all(|(a,b)|(a-b).abs()<0.0001));
}
#[test]fn unkeyed_radial_hole_on_the_revolved_bore_seam(){
    use solid_model::{ReferencePlane,PlaneSupport,HoleSpec};
    let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);
    d.try_sketch_add(sk,Outline::Rect{center:[8.5,5.],size:[7.,10.]}).unwrap();
    let stock=d.revolve(sk,360.).unwrap();
    let plane=d.add_reference_plane(ReferencePlane{support:PlaneSupport::Base(Plane::Yz),offset:20.},vec![]).unwrap();
    let sk=d.add_sketch_on_plane(plane).unwrap();
    d.sketch_add_point(sk,[0.,5.],&[]).unwrap();
    let hole=d.hole_at_sketch_points(stock,sk,HoleSpec::default(),2.,None).unwrap();d.set_hole_to_next(hole,true);
    // The independent exact integral is evaluated by closed_forms.py at R=12 and R=5, r=1, c=0.
    let want=PI*10.*119.-22.037332694677293;
    vol(&d,hole,want);
}
#[test]fn a_cones_exposed_generator_on_a_half_revolution(){
    let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);
    d.try_sketch_add(sk,Outline::Path{start:[5.,0.],segments:vec![Segment::Line{to:[12.,0.]},Segment::Line{to:[12.,10.]},Segment::Line{to:[7.,10.]}]}).unwrap();
    let stock=d.revolve(sk,180.).unwrap();
    let total=PI*5.*(144.-109./3.);vol(&d,stock,total);
    let sk=d.add_sketch_placed(Plane::Yz,[20.,5.,0.],[0.;3]).unwrap();d.try_sketch_add(sk,Outline::Rect{center:[0.;2],size:[1.,2.]}).unwrap();
    let (c,_)=d.extrude_on_body(CombineMode::Cut,stock,sk,-20.).unwrap();let want=3370.4411280466707/2.;
    vol(&d,c,want);d.set_extrusion_end(c,ExtrusionEnd::UpToNext,None).unwrap();vol(&d,c,want);
}
#[test]fn d_bore_hole_on_both_sides_of_its_straight_trim(){
    use solid_model::{ReferencePlane,PlaneSupport,HoleSpec};
    let mut d=Document::new();
    let outer=d.add(ShapeKind::Cylinder);d.set_shape(outer,Shape::Cylinder{radius:12.5,height:20.});d.set_position(outer,[0.;3]);
    let inner=d.add(ShapeKind::Cylinder);d.set_shape(inner,Shape::Cylinder{radius:3.,height:22.});d.set_position(inner,[0.;3]);
    let clip=box_at(&mut d,[15.,24.,20.],[-5.,0.,0.]);
    let negative=d.combine(CombineMode::Intersect,&[inner,clip]).unwrap();
    let stock=d.combine(CombineMode::Cut,&[outer,negative]).unwrap();let wants=[9274.498142885343, 9261.279410339144, 9261.443944729606];
    vol(&d,stock,wants[0]);
    for (n,x) in [20.,-20.].into_iter().enumerate(){
        let mut doc=Document::from_json(&d.to_json()).unwrap();
        let plane=doc.add_reference_plane(ReferencePlane{support:PlaneSupport::Base(Plane::Yz),offset:x},vec![]).unwrap();
        let sk=doc.add_sketch_on_plane(plane).unwrap();doc.sketch_add_point(sk,[1.5,0.],&[]).unwrap();
        let hole=doc.hole_at_sketch_points(stock,sk,HoleSpec::default(),1.3,None).unwrap();doc.set_hole_to_next(hole,true);vol(&doc,hole,wants[n+1]);
    }
}
#[test]fn first_failed_feature_history(){
    let text=std::fs::read_to_string(std::path::Path::new(&std::env::var("O").unwrap()).join("first-extrude.solid")).unwrap();
    let d=Document::from_json(&text).unwrap();let h=d.build_history(13,&mut MeshEngine::new(),&||false).unwrap();
    for i in d.items(){println!("history {} {} refs {:?} own? {:?}",i.id,i.name,d.inputs_of(i.id).iter().map(|k|k.id).collect::<Vec<_>>(),h.rows.get(&i.id).map(|r|(&r.waiting_for,r.failure.as_ref().map(|e|&e.message))));}
    let causes:Vec<_>=h.failed_items(&d).map(|i|i.id).collect();println!("history causes {causes:?}");
    assert_eq!(causes,vec![2]);
}
