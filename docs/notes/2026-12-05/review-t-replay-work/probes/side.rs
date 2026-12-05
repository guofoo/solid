use solid_model::{Document,Kind,ItemId,DrawRelation,SketchDatum,SketchRowDirection,LooseCurve,SketchPoint::At};
use solid_engine::{Constraint::*,Curve,Outline,Plane,Segment,P2};
use std::path::PathBuf;
fn sketch()->(Document,ItemId){let mut d=Document::new();let s=d.add_sketch(Plane::Xy);(d,s)}
fn line(d:&mut Document,s:u64,a:P2,b:P2)->u32{d.sketch_add_path(s,a,&[Segment::Line{to:b}],&[]).unwrap()[0]}
fn xy(d:&Document,s:u64,p:u32)->P2{d.sketch_geometry(s).unwrap().points.into_iter().find(|q|q.0==p).unwrap().1}
fn curve(d:&Document,s:u64,k:u32)->Curve{d.sketch_geometry(s).unwrap().curves.into_iter().find(|q|q.0==k).unwrap().1}
fn arc(d:&mut Document,s:u64,c:P2,r:f64,a:f64,b:f64)->u32{let at=|k:f64|[c[0]+r*k.to_radians().cos(),c[1]+r*k.to_radians().sin()];d.sketch_add_path(s,at(a),&[Segment::Arc{through:at((a+b)/2.),to:at(b)}],&[]).unwrap()[0]}
fn outline(d:&mut Document,s:u64,o:Outline)->Vec<u32>{let k=d.try_sketch_add(s,o).unwrap();let Kind::Sketch(ref sk)=d.item(s).unwrap().kind else{panic!()};sk.outlines.iter().find(|q|q.0==k).unwrap().1.clone()}
fn circ(d:&mut Document,s:u64,c:P2,r:f64)->u32{outline(d,s,Outline::Circle{center:c,radius:r})[0]}
fn log(d:&Document,s:u64)->String{let g=d.sketch_geometry(s).unwrap();format!("state={:?} curves={:?} relations={:?} points={:?}",d.sketch_state(s).map(|r|(r.freedom,&r.redundant)),g.curves,g.constraints,g.points)}
fn dir()->PathBuf{PathBuf::from(std::env::var("REVIEW_SIDE").unwrap())}
fn exercise(d:&mut Document,s:u64,c:u32,at:P2,label:&str)->bool{
    std::fs::write(dir().join(format!("{label}-before.solid")),d.to_json()).unwrap();
    let before=d.to_json();
    let outcome=d.sketch_trim(s,c,at);
    eprintln!("CASE {label} {outcome:?}\nAFTER {label} {}",log(d,s));
    if outcome.is_err(){assert_eq!(d.to_json(),before,"refusal mutated {label}");}
    std::fs::write(dir().join(format!("{label}-after.solid")),d.to_json()).unwrap();
    let restored=Document::from_json(&d.to_json());
    eprintln!("REOPEN {label}: {:?}",restored.as_ref().map(|o|(o.to_json()==d.to_json(),o.open_notes(),o.sketch_state(s).map(|a|(a.freedom,&a.redundant)))).map_err(|e|e.to_string()));
    outcome.is_ok()
}
#[test]fn meetings(){
    for inside in [false,true]{for tied in [false,true]{
        let(mut d,s)=sketch();let c=arc(&mut d,s,[0.,0.],10.,-90.,90.);
        let other=if inside{arc(&mut d,s,[5.,0.],5.,-65.,65.)}else{arc(&mut d,s,[15.,0.],5.,105.,255.)};
        if tied{d.sketch_constrain(s,Tangent(c,other)).unwrap();}
        exercise(&mut d,s,c,[7.071,7.071],&format!("arc-inner{inside}-related{tied}"));
    }}
    for click_arc in [true,false]{
        let(mut d,s)=sketch();let a=arc(&mut d,s,[0.,0.],10.,0.,90.);let l=line(&mut d,s,[-10.,10.],[10.,10.]);
        exercise(&mut d,s,if click_arc{a}else{l},if click_arc{[7.071,7.071]}else{[5.,10.]},"line-tangent-arc-end".to_owned().add_flag(click_arc).as_str());
    }
    let(mut d,s)=sketch();let l=line(&mut d,s,[-10.,0.],[10.,0.]);line(&mut d,s,[0.,-5.],[0.,5.]);line(&mut d,s,[-5.,-5.],[5.,5.]);
    exercise(&mut d,s,l,[0.,0.],"exactly-on-junction");exercise(&mut d,s,l,[5.,0.],"three-at-junction");
    let(mut d,s)=sketch();let c=circ(&mut d,s,[0.,0.],10.);line(&mut d,s,[-20.,10.],[20.,10.]);
    exercise(&mut d,s,c,[10.,0.],"single-touch");
}
trait Flag{fn add_flag(self,b:bool)->String;}impl Flag for String{fn add_flag(self,b:bool)->String{format!("{self}-{b}")}}
#[test]fn extended_line_and_guides(){
    let(mut d,s)=sketch();let l=line(&mut d,s,[0.,0.],[10.,0.]);let l2=line(&mut d,s,[20.,0.],[20.,8.]);
    let end=curve(&d,s,l2).ends().unwrap().0;d.sketch_constrain(s,PointOn(end,l)).unwrap();
    let mut other=Document::from_json(&d.to_json()).unwrap();exercise(&mut d,s,l,[5.,0.],"disjoint-extended-target");exercise(&mut other,s,l2,[20.,4.],"disjoint-extended-cutter");
    let(mut d,s)=sketch();let l=line(&mut d,s,[-10.,0.],[10.,0.]);let g=d.sketch_add_curve(s,LooseCurve::Line{a:At([0.,-10.]),b:At([0.,10.])}).unwrap();
    exercise(&mut d,s,g,[0.,3.],"trim-centreline");exercise(&mut d,s,l,[3.,0.],"cut-by-centreline");
}
#[test]fn rectangle_fillet_and_slot(){
    let(mut d,s)=sketch();let q=outline(&mut d,s,Outline::Rect{center:[0.,0.],size:[30.,20.]});
    let anchor=curve(&d,s,q[0]).ends().unwrap().1;
    let mut fil=Document::from_json(&d.to_json()).unwrap();let f=fil.sketch_fillet(s,anchor,3.).unwrap();eprintln!("FILLET {f} {}",log(&fil,s));
    line(&mut fil,s,[7.,-15.],[7.,-5.]);exercise(&mut fil,s,q[0],[10.,-10.],"fillet-adjacent");
    let h=d.sketch_constrain(s,Equal(q[0],q[1]));eprintln!("square equal: {h:?}");
    let (a,b)=curve(&d,s,q[0]).ends().unwrap();let (p,v)=(xy(&d,s,a),xy(&d,s,b));let x=(p[0]+v[0])/2.;line(&mut d,s,[x,p[1]-5.],[x,p[1]+5.]);
    exercise(&mut d,s,q[0],[(p[0]+x)/2.,p[1]],"rectangle-equal");
    let(mut d,s)=sketch();d.sketch_slot(s,[-10.,0.],[10.,0.],8.).unwrap();
    let a=d.sketch_geometry(s).unwrap().curves.into_iter().find(|(_,c)|matches!(c,Curve::Arc{center,..} if xy(&d,s,*center)[0]>0.)).unwrap().0;
    line(&mut d,s,[5.,0.],[20.,0.]);exercise(&mut d,s,a,[12.83,2.83],"slot-arc");
}
#[test]fn dimensions(){
    let(mut d,s)=sketch();let l=line(&mut d,s,[0.,0.],[20.,0.]);let(a,b)=curve(&d,s,l).ends().unwrap();
    let ref_p=d.sketch_add_point(s,[0.,8.],&[]).unwrap();let m=d.sketch_add_point(s,[10.,0.],&[]).unwrap();
    for r in [Length(l,20.),Distance(ref_p,a,8.),Distance(ref_p,b,464_f64.sqrt()),Midpoint(m,l)]{eprintln!("ADD {r:?} {:?}",d.sketch_constrain(s,r));}
    line(&mut d,s,[4.,-4.],[4.,5.]);exercise(&mut d,s,l,[1.,0.],"four-dimensions");
    let(mut d,s)=sketch();let c=circ(&mut d,s,[0.,0.],10.);d.sketch_constrain(s,Diameter(c,20.)).unwrap();line(&mut d,s,[6.,-20.],[6.,20.]);exercise(&mut d,s,c,[10.,0.],"diameter");
}
#[test]fn copies_and_sources(){
    for op in ["mirror","row","ring","offset"]{for source in [true,false]{
        let(mut d,s)=sketch();let c=circ(&mut d,s,[15.,0.],4.);let size=d.sketch_constrain(s,Diameter(c,8.)).unwrap();
        let copy=match op{
            "mirror"=>{let a=d.sketch_datum(s,SketchDatum::VerticalAxis).unwrap();d.sketch_mirror(s,&[c],a).unwrap()[0]},
            "row"=>d.sketch_row(s,&[c],3,20.,SketchRowDirection::X).unwrap()[0],
            "ring"=>{let a=d.sketch_datum(s,SketchDatum::Origin).unwrap();d.sketch_ring(s,&[c],3,a).unwrap()[0]},
            _=>d.sketch_offset(s,&[c],3.).unwrap()[0]};
        let target=if source{c}else{copy};let Curve::Circle{center,radius}=curve(&d,s,target) else{panic!()};let p=xy(&d,s,center);let x=p[0]+0.8*radius;
        line(&mut d,s,[x,p[1]-1.05*radius],[x,p[1]+1.05*radius]);
        let label=format!("{op}-{}",if source{"source"}else{"copy"});
        let pat=|doc:&Document|{let Kind::Sketch(ref sk)=doc.item(s).unwrap().kind else{panic!()};sk.sketch_pattern(c).is_some()};
        let was=pat(&d);let ok=exercise(&mut d,s,target,[p[0]+radius,p[1]],&label);
        if ok{let now=pat(&d);let resized=d.sketch_set_dimension(s,size,10.);eprintln!("COPY {label} editable {was} -> {now}, resized {resized:?}, {}",log(&d,s));}
    }}
}
#[test]fn lost_cutter_length(){
    let(mut d,s)=sketch();let l=line(&mut d,s,[0.,0.],[20.,0.]);let cut=line(&mut d,s,[5.,-4.],[5.,6.]);d.sketch_constrain(s,Length(cut,10.)).unwrap();exercise(&mut d,s,l,[2.,0.],"untouched-cutter-length");
}
#[test]fn round_loses_dimension_later(){
    let(mut d,s)=sketch();let a=arc(&mut d,s,[0.,0.],10.,0.,180.);d.sketch_constrain(s,Diameter(a,20.)).unwrap();
    line(&mut d,s,[6.,2.],[6.,13.]);line(&mut d,s,[-4.,2.],[-4.,13.]);
    if exercise(&mut d,s,a,[0.,10.],"split-sized-round"){
        let c=curve(&d,s,a);let(p,q)=c.ends().unwrap();let(p,q)=(xy(&d,s,p),xy(&d,s,q));let n=(p[0]+q[0]).hypot(p[1]+q[1]);let k=[10.*(p[0]+q[0])/n,10.*(p[1]+q[1])/n];
        exercise(&mut d,s,a,k,"remove-identity-round");
    }
}
#[test]fn later_loss_of_straightness(){
    let(mut d,s)=sketch();let l=line(&mut d,s,[0.,0.],[40.,20.]);let m=line(&mut d,s,[10.,-10.],[10.,20.]);let n=line(&mut d,s,[20.,-10.],[20.,30.]);
    // Both crossing neighbours stay geometrically whole, now split at the new endpoints.
    if exercise(&mut d,s,l,[15.,7.5],"split-oblique"){
        // Add another end exactly at its outside end. Remove the retained long piece.
        line(&mut d,s,[40.,20.],[40.,30.]);exercise(&mut d,s,l,[30.,15.],"remove-identity-line");
        eprintln!("forward cutter names {m} {n}");
    }
}
#[test]fn manual_and_drag(){
    let mut d=Document::open(&dir().parent().unwrap().join("blank-complete.solid")).unwrap();let s=d.items()[0].id;
    let g=d.sketch_geometry(s).unwrap();for (p,at) in g.points{let mut copy=Document::from_json(&d.to_json()).unwrap();let r=copy.sketch_move_point(s,p,[at[0]+2.,at[1]-3.]);eprintln!("DRAG {p} {r:?} delta={:?}",[xy(&copy,s,p)[0]-at[0],xy(&copy,s,p)[1]-at[1]]);}
    for c in [Tangent(4,1),PointOn(6,1),Coincident(6,6)]{eprintln!("MANUAL {c:?} {:?}",d.sketch_constrain(s,c));}
    let t=d.sketch_geometry(s).unwrap().constraints.into_iter().find(|(_,c)|matches!(c,Tangent(4,1))).unwrap().0;
    assert!(d.sketch_unconstrain(s,t));eprintln!("minus tangent {}",log(&d,s));eprintln!("manual restore {:?}",d.sketch_constrain(s,Tangent(4,1)));eprintln!("restored {}",log(&d,s));
}

