include!("cpu.rs");
use std::f64::consts::PI;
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
fn fbuild(s:Solid,name:&str){
 eprintln!("BEGIN\t{name}");
 let (a,b)=cpu();
 let m=disp::final_mesh(s);
 let (u,v)=cpu();
 match m {
 Ok(m)=>{
 let x=BodyMeasures::from_mesh(&m,0.);
 let sv=m.shown_volume(0.);
 let mut gap=f64::INFINITY;
 if name.contains("bev") {
 let fields:Vec<_>=name.split('_').collect();
 let c:f64=fields[1].parse().unwrap();
 for (_,tri) in m.face_triangles(){for [x,y,z] in tri{
 let a=if name.starts_with("cyl"){30.-x.hypot(z)}else{40.-x};
 let b=30.-y;
 if (a-b).abs()<=c+1e-6 && a>0.01 && b>0.01 && a+b>c+0.01 {gap=gap.min((a+b-c)/2f64.sqrt());}
 }}
 }
 eprintln!("FROW\t{name}\t{}\t{:.12}\t{:.12}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}",m.exact,m.volume,m.area,measure_text(sv,None).unwrap_or("NA".into()),shown_step(sv.error),gap,x.size_and_volume(),m.approximation_reason(),u-a,v-b);
 }
 Err(e)=>eprintln!("ERR\t{name}\t{e}")
 }
}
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
