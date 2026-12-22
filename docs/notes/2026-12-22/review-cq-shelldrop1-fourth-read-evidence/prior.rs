use solid_engine::*;use solid_model::Kind;
use solid_model::{Document,Shape,ShapeKind};
fn measure(key:&str,s:Solid){
 let mut eng=MeshEngine::new();
 let m=match eng.build_within(&s,std::time::Duration::from_secs(120)){
 Ok(m)=>m,Err(e)=>{eprintln!("ERR\t{key}\t{}",e.message);return}
 };
 let v=m.shown_volume(0.);let a=m.shown_area(0.);let (c,ce)=m.shown_centre(0.);let dims=m.shown_size(0.);
 let mut values=vec![];
 for (i,b) in [v,a,Bounded{value:c[0],error:ce},Bounded{value:c[1],error:ce},Bounded{value:c[2],error:ce}].into_iter().enumerate(){
 let txt=match b.readable(if i<2{None}else{Some(dims[i-2].value)}){Some(v)=>format!("{v:.3}"),None=>"NA".into()};
 values.push(format!("{}\t{}",txt,shown_step(b.error)));
 }
 eprintln!("BUILT\t{key}\t{}\t{:.12}\t{:.12}\t{:?}\t{}\t{:?}\t{:?}",m.exact,m.volume,m.area,m.centre,values.join("\t"),m.approximation_reason(),dims.map(|d|d.value));
}
#[test]fn wide(){
 for p in [0.,1e7,2e7,3.5e7,3.52e7,3.6e7,5e7,1e8,3.51e7,3.53e7,6e7,9e7,1.1e8,1.5e8,1.6e8,2e8,3e8,5e8,8e8,1e9,1.1e9,1.2e9,1.5e9,2e9]{for t in [4.,8.]{
 let key=format!("wide_{p}_{t}");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 if d.sketch_add(sk,Outline::Rect{center:[p,0.],size:[128.,96.]}).is_none(){eprintln!("ERR\t{key}\tsketch rejected");continue;}
 let ex=d.extrude(sk,64.).unwrap();
 let shell=d.shell(ex,t,Some(FacePick{point:[p,0.,64.],normal:[0.,0.,1.]})).unwrap();
 let data=d.to_json();let d=Document::from_json(&data).unwrap();
 let s=d.tagged_solid_of(shell).unwrap();
 measure(&key,s);
 }}
}
#[test]fn saved(){
 eprintln!("BEGIN saved");
 let d=Document::open(std::path::Path::new(concat!(env!("B"),"/wide_wide_trial.solid.unchecked"))).unwrap();
 let s=d.tagged_solid_of(d.items().last().unwrap().id).unwrap();
 let m=MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)).unwrap();
 for z in [0.,8.,64.]{
 let area:f64=m.face_triangles().filter(|(_,t)| t.iter().all(|p|(p[2]-z).abs()<1e-5)).map(|(_,[a,b,c])|((b[0]-a[0])*(c[1]-a[1])-(c[0]-a[0])*(b[1]-a[1])).abs()*0.5).sum();
 eprintln!("SECTION {z} {area}");}
 let mut file=StepFile::default();
 eprintln!("BEGIN STEP");
 let result=file.add("Wide",&s,[0.;3],[0.;3]); eprintln!("STEP {result:?}"); if result.is_ok(){eprintln!("STEP bytes {:?}",file.finish().map(|v|v.len()));}
 measure("saved",s);
}
#[test]fn farfil(){
 for p in [0.,1e6,1e7,3.6e7]{
 let key=format!("farfil_{p}_true");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 if d.sketch_add(sk,Outline::Rect{center:[p,0.],size:[20.,24.]}).is_none(){eprintln!("ERR\t{key}\tsketch rejected");continue;}
 let ex=d.extrude(sk,12.).unwrap();
 let fil=d.fillet(ex,2.,vec![[p-10.,0.,12.]]).unwrap();
 let shell=d.shell(fil,1.,Some(FacePick{point:[p+2.,12.,8.],normal:[0.,1.,0.]})).unwrap();
 measure(&key,d.tagged_solid_of(shell).unwrap());
 }
}
#[test]fn caps(){
 for (w,h,l,t,r) in [(20.,12.,24.,1.,2.),(128.,64.,96.,8.,16.)]{
 for p in [0.,1e6,1e7,3.5e7,3.6e7,5e7,3.52e7,1e8,1.1e8,-3.6e7]{
 for ax in [0,1]{
 let key=format!("caps_{w}_{p}_{ax}");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 let (size,edge,pick)=if ax==1{([w,l],[p-w/2.,0.,h],FacePick{point:[p, l/2.,h/2.],normal:[0.,1.,0.]})}
 else{([l,w],[p,-w/2.,h],FacePick{point:[p+l/2.,0.,h/2.],normal:[1.,0.,0.]})};
 if d.sketch_add(sk,Outline::Rect{center:[p,0.],size}).is_none(){eprintln!("ERR\t{key}\tsketch rejected");continue;}
 let ex=d.extrude(sk,h).unwrap();
 let fil=d.fillet(ex,r,vec![edge]).unwrap();
 let shell=d.shell(fil,t,Some(pick)).unwrap();
 let d=Document::from_json(&d.to_json()).unwrap();
 let s=d.tagged_solid_of(shell).unwrap();let miss=d.sketch_miss(shell);measure(&key,s);
}}}}
#[test]fn profiles(){
 for p in [0.,1e6,1e7,3.5e7,3.52e7,3.6e7,5e7,1e8]{for width in [20.,100.]{
 let key=format!("profile_{p}_{width}");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 if d.sketch_add(sk,Outline::Rect{center:[p,0.],size:[width,24.]}).is_none(){eprintln!("ERR\t{key}\tsketch");continue;}
 let Some(ex)=d.extrude(sk,12.) else{eprintln!("ERR\t{key}\textrude");continue;};
 let Some(shell)=d.shell(ex,1.,Some(FacePick{point:[p,0.,12.],normal:[0.,0.,1.]})) else{eprintln!("ERR\t{key}\tshell");continue;};
 let s=d.tagged_solid_of(shell).unwrap();eprintln!("STOCK {s:?}");
 measure(&key,s);
 }}
}
#[test]fn placed(){
 for p in [1e6,1e7,3.6e7,5e7,1e8] {for fillet in [false,true] {
 let key=format!("placed_{p}_{fillet}");eprintln!("BEGIN {key}");
 let a=Solid::Box{size:[20.,24.,12.]};
 let b=if fillet{Solid::Fillet{solid:Box::new(a),radius:2.,edges:vec![[-10.,0.,6.]]}}else{a};
 let x=Solid::Placed{solid:Box::new(b),position:[p,0.,0.],rotation:[0.;3]};
 let shell=Solid::Shell{solid:Box::new(x),thickness:1.,open:vec![FacePick{point:[p+2.,12.,2.],normal:[0.,1.,0.]}]};
 measure(&key,shell);
 }}
}

#[test]fn tracked(){
 for f in include_str!(concat!(env!("P"),"/read2/parts")).lines(){
 let doc=Document::open(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(f).as_path()).unwrap();
 for it in doc.items().iter().filter(|it|matches!(it.kind,Kind::Shell{..})){
 let key=format!("part_{f}_{}",it.id);eprintln!("BEGIN {key}");measure(&key,doc.tagged_solid_of(it.id).unwrap());
 }
 }}
fn fsolid(kind:&str,c:f64,t:f64,n:usize)->Solid{
 let pick=|point,normal| FacePick{point,normal};
 let cyl=kind.starts_with("cyl"); let l=kind=="concave";
 let (body,p,open)=if cyl{
 (Solid::Cylinder{radius:30.,top_radius:30.,height:60.},[30.,30.,0.],vec![pick([12.,-30.,0.],[0.,-1.,0.]),pick([12.,30.,0.],[0.,1.,0.]),pick([0.;3],[-1.,0.,0.])])
 }else{
 let s=if l{Solid::Extrude{profile:Profile{outlines:vec![Outline::Path{start:[-40.,-30.],segments:[[40.,-30.],[40.,0.],[0.,0.],[0.,30.],[-40.,30.]].into_iter().map(|to|Segment::Line{to}).collect()}]},plane:Plane::Xy,height:40.,both:true}}else{Solid::Box{size:[80.,60.,40.]}};
 (s,if l{[0.;3]}else{[40.,30.,0.]},vec![pick([-20.,-10.,-20.],[0.,0.,-1.]),pick([-20.,-10.,20.],[0.,0.,1.]),pick([-40.,0.,0.],[-1.,0.,0.])])
 };
 let mut a=if kind.ends_with("bev"){Solid::Chamfer{solid:Box::new(body),size:c,edges:vec![p]}}else{Solid::Fillet{solid:Box::new(body),radius:c,edges:vec![p]}};
 if cyl && n==3 {a=Solid::Boolean{mode:BoolMode::Difference,a:Box::new(a),tools:vec![Solid::Placed{solid:Box::new(Solid::Box{size:[80.,80.,80.]}),position:[-40.,0.,0.],rotation:[0.;3]}]};}
 Solid::Shell{solid:Box::new(a),thickness:t,open:open[..n].to_vec()}
}
fn fbuild(s:Solid,name:&str){eprintln!("BEGIN {name}");measure(name,s);}
#[test] fn sides(){
 for kind in ["boxbev","cylbev","boxround","cylround","concave"]{
 for (c,t) in [(2.,1.),(2.,2.),(2.,4.),(1.5,2.),(1.2,2.),(0.4,0.5),(0.8,1.)]{
 if !kind.ends_with("bev") && c!=2.{continue;}
 for n in 0..=3{fbuild(fsolid(kind,c,t,n),&format!("{kind}_{c}_{t}_{n}"));}
 }}
 for x in [0.,-8.]{fbuild(history_plate(x),&format!("plate_{x}"));}
}
fn history_plate(union_x: f64) -> Solid {
    let base = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Rect {
                center: [0.0, 0.0],
                size: [100.0, 60.0],
            }],
        },
        plane: Plane::Xz,
        height: 10.0,
        both: false,
    };
    let boss = Solid::Placed {
        solid: Box::new(Solid::Extrude {
            profile: Profile {
                outlines: vec![Outline::Circle {
                    center: [25.0, 0.0],
                    radius: 12.0,
                }],
            },
            plane: Plane::Xz,
            height: 20.0,
            both: false,
        }),
        position: [0.0, 10.0, 0.0],
        rotation: [0.0; 3],
    };
    let combined = Solid::Placed {
        solid: Box::new(Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(base),
            tools: vec![boss],
        }),
        position: [union_x, 0.0, 0.0],
        rotation: [0.0; 3],
    };
    let h1 = Solid::Hole {
        solid: Box::new(combined),
        shape: HoleShape::default(),
        diameter: 6.0,
        depth: None,
        at: FacePick {
            point: [union_x - 40.0, 10.0, 20.0],
            normal: [0.0, 1.0, 0.0],
        },
    };
    let drilled = if union_x == 0.0 {
        Solid::Hole {
            solid: Box::new(h1),
            shape: HoleShape::default(),
            diameter: 6.0,
            depth: None,
            at: FacePick {
                point: [40.0, 10.0, 20.0],
                normal: [0.0, 1.0, 0.0],
            },
        }
    } else {
        h1
    };
    let fillet1 = Solid::Fillet {
        solid: Box::new(drilled),
        radius: 5.0,
        edges: vec![
            [union_x - 50.0, 5.0, 30.0],
            [union_x + 50.0, 5.0, 30.0],
            [union_x + 50.0, 5.0, -30.0],
        ],
    };
    let chamfer1 = Solid::Chamfer {
        solid: Box::new(fillet1),
        size: 1.5,
        edges: vec![[union_x + 13.0, 30.0, 0.0]],
    };
    let fillet2 = Solid::Fillet {
        solid: Box::new(chamfer1),
        radius: 3.0,
        edges: vec![[union_x + 13.0, 10.0, 0.0]],
    };
    Solid::Shell {
        solid: Box::new(fillet2),
        thickness: 2.0,
        open: vec![FacePick {
            point: [union_x - 19.25346, 0.0, 0.0],
            normal: [0.0, -1.0, 0.0],
        }],
    }
}

#[test] fn real(){
 for l in [5e6,7e7,7.02e7,7.04e7,8e7,1e8]{
 let key=format!("bar_{l}"); eprintln!("BEGIN {key}");
 let mut d=Document::new();let id=d.add(ShapeKind::Box);
 d.set_shape(id,Shape::Box{width:l,height:100.,depth:100.});
 let f=FacePick{point:[0.,50.,0.],normal:[0.,1.,0.]};
 let shell=d.shell(id,2.,Some(f)).unwrap();
 let s=d.tagged_solid_of(shell).unwrap();
 eprintln!("SOLID {s:?}");measure(&key,s);
 }
 for (k,offset) in [(1.,1e6),(1.,1e7),(1.,0.),(100.,0.)]{
 for t in [0.05,0.06,0.1,0.2,0.5,1.,2.,5.]{
 if offset!=0. && t!=1. && t!=0.05{continue;}
 let key=format!("soft_{k}_{offset}_{t}"); eprintln!("BEGIN {key}");
 let mut d=Document::new();let id=d.add(ShapeKind::Box);
 d.set_shape(id,Shape::Box{width:20.*k,height:24.*k,depth:12.*k});
 let fil=d.fillet(id,2.*k,vec![[-10.*k,0.,6.*k]]).unwrap();
 d.set_position(fil,[offset,offset+12.*k,offset]);
 let f=FacePick{point:[2.*k,12.*k,2.*k],normal:[0.,1.,0.]};
 let shell=d.shell(fil,t,Some(f)).unwrap();
 let s=d.tagged_solid_of(shell).unwrap();
 if t==1.{eprintln!("SOLID {s:?}");}
 measure(&key,s);
 }}
}


fn case(name:&str,x:f64,y:f64){
 let key=format!("{name}_{x}_{y}");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 let (outline,h,point,normal,t)=match name{
 "box4"|"box8"|"limit"=>(Outline::Rect{center:[x,y],size:[128.,96.]},64.,[x,y,64.],[0.,0.,1.],if name=="box4"{4.}else{8.}),
 "fil"=>(Outline::Rect{center:[x,y],size:[96.,128.]},64.,[x+48.,y,32.],[1.,0.,0.],8.),
 "turn"|"turnM"|"ring"=>(Outline::Path{start:[x,y],segments:[[x+10.,y],[x+10.,y+24.],[x,y+24.]].into_iter().map(|to|Segment::Line{to}).collect()},0.,[x+2.,y+24.,0.],[0.,1.,0.],2.),
 _=>(Outline::Circle{center:[x,y],radius:12.},20.,[x,y,0.],[0.,0.,-1.],2.)};
 let open=FacePick{point,normal};
 let s=if name.ends_with("M")||name=="ring"{
 if d.sketch_add(sk,outline).is_none(){eprintln!("REJECT\t{key}\tsketch");return;}
 let Some(mut id)=(if h==0.{d.revolve(sk,360.)}else{d.extrude(sk,h)})else{eprintln!("REJECT\t{key}\tstock");return;};
 if h>0.{id=d.chamfer(id,1.5,vec![[x+12.,y,20.]]).unwrap();}
 let root=d.shell(id,t,Some(open)).unwrap();d.tagged_solid_of(root).unwrap()
 }else{
 let profile=Profile{outlines:vec![outline]};let plane=Plane::Xy;
 let mut a=if h==0.{Solid::Revolve{profile,plane,angle:360.}}else{Solid::Extrude{profile,plane,height:h,both:false}};
 if h==20.{a=Solid::Chamfer{solid:Box::new(a),size:1.5,edges:vec![[x+12.,y,20.]]};}
 if name=="fil"{a=Solid::Fillet{solid:Box::new(a),radius:16.,edges:vec![[x,y-64.,64.]]};}
 Solid::Shell{solid:Box::new(a),thickness:t,open:vec![open]}};
 match MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)){
 Ok(m)=>{let b=m.shown_volume(0.);let a=m.shown_area(0.);
 eprintln!("ROW\t{key}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}",m.exact,m.volume,m.area,m.centre,b.error,a.error,shown_step(b.error),shown_step(a.error),b.readable(None),a.readable(None),m.approximation_reason());}
 Err(e)=>eprintln!("REJECT\t{key}\t{}",e.message)}
}
#[test]fn routes(){
 for p in [0.,1e5,1e6,1e7,3.5e7,3.52e7,3.6e7,5e7,1e8,-1e8]{
 for name in ["box4","box8","fil"]{case(name,p,0.)}
 if p==3.52e7||p==3.6e7{continue;}
 case("post",p,0.);if p!=0.{case("post",0.,p);}case("turn",0.,p);}
 if std::env::var_os("TABLE").is_some(){return;}
 for p in [1e5,1e6,1e7,-1e5,-1e6,-1e7]{
 for (x,y) in [(p,0.),(0.,p),(p,p)] {case("postM",x,y);}
 case("turnM",0.,p);case("ring",p.abs(),p);}
 for p in [-1e6,-3.6e7,3.6e7,-5e7] {for n in ["box4","box8","fil"]{for (x,y) in [(0.,p),(p,p),(p,-p)]{case(n,x,y);}}}
 for p in [1.1e8,1.2e8,1.33e8,1.35e8,1.5e8,1.6e8,2e8,2.5e8,2.7e8,3e8,5e8,1e9,1.1e9,1.2e9,2e9]{case("limit",p,0.);}
}
mod neck{
use solid_model::Document;
use solid_engine::*;
fn probe(key:&str,n:usize,w:f64,y:f64,t:f64,mode:&str,px:f64){
 eprintln!("BEGIN\t{key}\t{n}\t{w}\t{y}\t{t}\t{mode}\t{px}");
 let mut path=vec![];
 let lo=y-w/2.;let hi=y+w/2.;
 for i in 0..n{let x=i as f64*30.;path.push([x+20.,0.]);if i+1<n{path.extend([[x+20.,lo],[x+30.,lo],[x+30.,0.]])}}
 for i in (0..n).rev(){let x=i as f64*30.;if i+1==n{path.push([x+20.,20.]);}path.push([x,20.]);if i>0{path.extend([[x,hi],[x-10.,hi],[x-10.,20.]])}}
 let outline=Outline::Path{start:[0.,0.],segments:path.into_iter().map(|to|Segment::Line{to}).collect()};
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);d.sketch_add(sk,outline.clone()).unwrap();
 let stock=d.extrude(sk,10.).unwrap();
 let entry=|x,y|FacePick{point:[x,y,10.],normal:[0.,0.,1.]};
 let mut id=stock;
 if matches!(mode,"one"|"both"|"mirror"|"pair"|"rightM"){id=d.hole(id,2.,None,entry(if mode=="rightM"{37.}else{7.},7.)).unwrap();}
 let seed=id;
 if matches!(mode,"mirror"|"pair"|"rightM"){id=d.mirror_with_mode(id,Plane3::Yz,if mode=="pair"{25.}else{0.},true,false).unwrap();}
 if matches!(mode,"both"|"right"){id=d.hole(id,2.,None,entry(37.,7.)).unwrap();}
 let pick=entry(px,if px==5.{5.}else{7.});
 let root=d.shell(id,t,Some(pick)).unwrap();
 let solid=if mode=="direct"{Solid::Shell{solid:Box::new(Solid::Extrude{plane:Plane::Xy,height:10.,both:false,profile:Profile{outlines:vec![outline]}}),thickness:t,open:vec![pick]}}else{d.tagged_solid_of(root).unwrap()};
super::measure(&format!("neck_{key}"),solid);}
#[test]fn neck(){
 let a="full";
 probe("app",2,2.,10.,2.,"mirror",12.);
 if a=="app"{return;}
 for (k,mode,p) in [("plain12","plain",12.),("plain5","plain",5.),("direct5","direct",5.),("one","one",12.),("right","right",12.),("both","both",12.),("pair","pair",12.),("otherMirror","rightM",12.)]{probe(k,2,2.,10.,2.,mode,p);}
 if a=="short"{return;}
 for mode in ["mirror","plain","one"]{
 for w in [1.,3.9,4.,4.1,6.]{probe(&format!("{mode}_w{w}"),2,w,10.,2.,mode,12.);}
 probe(&format!("{mode}_thin"),2,2.,10.,1.,mode,12.);
 probe(&format!("{mode}_three"),3,2.,10.,2.,mode,12.);
 probe(&format!("{mode}_low"),2,2.,6.,2.,mode,12.);
 }}
}
