//! A bent Sweep and its later features (N-540). The same profiles and paths
//! drive the engine measurements and the documents in the count table.

use solid_engine::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

fn frame(plane: Plane) -> SketchFrame {
    SketchFrame { plane, position: [0.; 3], rotation: [0.; 3] }
}
fn circle(radius: f64) -> Outline {
    Outline::Circle { center: [0.; 2], radius }
}
fn profile(outlines: Vec<Outline>) -> Profile {
    Profile { outlines }
}
fn rail(r: f64, kind: &str) -> (SweepPath, f64, f64) {
    use Segment::*;
    let arc = |a: f64| {
        let xy = |t: f64| [r * t.sin(), r * (1. - t.cos())];
        Arc { through: xy(a / 2.), to: xy(a) }
    };
    let (segments, l, t) = match kind {
        "line" => (vec![Line { to: [2. * r, 0.] }], 2. * r, 0.),
        "LAL" => (
            vec![
                Line { to: [r, 0.] },
                Arc { through: [1.6 * r, 0.2 * r], to: [2. * r, r] },
                Line { to: [2. * r, 2. * r] },
            ],
            (2. + PI / 2.) * r,
            PI / 2.,
        ),
        "S" => (
            vec![
                Arc { through: [0.6 * r, 0.2 * r], to: [r, r] },
                Arc { through: [1.2 * r, 1.6 * r], to: [2. * r, 2. * r] },
            ],
            PI * r,
            0.,
        ),
        "closed" => {
            (vec![Arc { through: [r, r], to: [0., 2. * r] }, Arc { through: [-r, r], to: [0., 0.] }], TAU * r, TAU)
        }
        _ => {
            let a = kind.parse::<f64>().unwrap().to_radians();
            (vec![arc(a)], a * r, a)
        }
    };
    (SweepPath { frame: frame(Plane::Xy), start: [0.; 2], segments, closed: kind == "closed" }, l, t)
}
fn sweep(r: f64, k: &str, p: &str, s: f64) -> (Solid, Measures) {
    let (path, l, t) = rail(r, k);
    let d = match p {
        "in" => s / 4.,
        "out" => -s / 4.,
        _ => 0.,
    };
    let (out, a) = match p {
        "round" => (vec![circle(s / 2.)], PI * s * s / 4.),
        "tube" => (vec![circle(s / 2.), circle(s / 4.)], 3. * PI * s * s / 16.),
        _ => {
            let h = if d == 0. { s } else { 0.75 * s };
            (vec![Outline::Rect { center: [0., d], size: [s, h] }], s * h)
        }
    };
    (
        Solid::Sweep {
            profile: Box::new(ProfileSection { frame: frame(Plane::Yz), profile: profile(out) }),
            path: Box::new(path),
        },
        measures(r, k, p, s, d, a, l - d * t),
    )
}

struct Measures {
    volume: f64,
    area: f64,
    centre: P3,
}

// Pappus gives the volume and wall area from the section and its perimeter.
// For the centre of a bend, a strip at radius rho contributes in proportion
// to rho. Its mean radius is E[rho²]/E[rho] = a + variance/a. Average the
// radial direction along the arc, then weight each leg by its volume.
fn measures(r: f64, path: &str, profile: &str, s: f64, d: f64, section: f64, length: f64) -> Measures {
    let h = if d == 0. { s } else { 0.75 * s };
    let (perimeter, variance) = match profile {
        "round" => (PI * s, s * s / 16.),
        "tube" => (1.5 * PI * s, 5. * s * s / 64.),
        _ => (2. * (s + h), h * h / 12.),
    };
    let a = r - d;
    let b = r + d;
    let rho = a + variance / a;
    let quarter = rho / FRAC_PI_2;
    let [x, y] = match path {
        "line" => [r, d],
        "closed" => [0., r],
        "LAL" => {
            let arc = a * FRAC_PI_2;
            let x = (r * r / 2. + arc * (r + quarter) + r * (2. * r - d)) / length;
            [x, 2. * r - x]
        }
        "S" => {
            let other = (b + variance / b) / FRAC_PI_2;
            [(a * quarter + b * (2. * r - other)) / (a + b), (a * (r - quarter) + b * (r + other)) / (a + b)]
        }
        _ => {
            let t = path.parse::<f64>().unwrap().to_radians();
            [rho * (1. - t.cos()) / t, r - rho * t.sin() / t]
        }
    };
    Measures {
        volume: section * length,
        area: perimeter * length + if path == "closed" { 0. } else { 2. * section },
        centre: [x, y, 0.],
    }
}

fn routes() -> [(&'static str, MeshEngine); 3] {
    [("new", MeshEngine::new()), ("command", MeshEngine::for_command()), ("mesh", MeshEngine::mesh_only())]
}

fn main(){
 use std::io::Write;
 let mut out=std::fs::File::create("results.tsv").unwrap();
 writeln!(out,"group\tdeg\tr\tshape\tsize\tspan\ttype\tf\troute\tvolume\tarea\tx\ty\tz\tstate\twhy\traw\tavol\tv\ta\tcx\tcy\tcz\ttv\tta\ttc\tfv\tfa\tspan3\tform\tve\tae\tce").unwrap();
 let mut run=|g:&str,k:usize,r:f64,p:&str,size:f64,span:usize,scale:f64,kind:&str|{
 let s=r*size;
 let (mut b,t)=sweep(r,&k.to_string(),p,s);
 if span>0{
 let xy=|i:f64|{let t=(span as f64*i).to_radians();[r*t.sin(),r*(1.-t.cos())]};
 if let Solid::Sweep{path,..}=&mut b{path.segments=(0..k/span).map(|i|Segment::Arc{through:xy(i as f64+0.5),to:xy((i+1)as f64)}).collect();}
 }
 let y=match p{"in"=>s/4.,"out"=>-s/4.,_=>0.};
 let pt=[0.,y,s/2.];
 for (route,mut e)in routes(){
 {
 let f=scale*s.min((r-s*0.625)*(k as f64).to_radians());
 {
 let id=format!("{g}\t{k}\t{r}\t{p}\t{size}\t{span}\t{kind}\t{f}\t{route}\t{}\t{}\t{}\t{}\t{}",t.volume,t.area,t.centre[0],t.centre[1],t.centre[2]);
 let solid=Box::new(b.clone());let edges=vec![pt];
 let q=if kind=="chamfer"{Solid::Chamfer{solid,edges,size:f}}else{Solid::Fillet{solid,edges,radius:f}};
 let m=match e.build(&q){Ok(v)=>v,Err(err)=>{writeln!(out,"{id}\tfailed\t{}",err.message).unwrap();continue}};
 assert!(!m.exact);
 for form in 0..1{
 
 let (tv,ta,tc,fv,fa)=(0.,0.,0.,0.,0.);let sz=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]].map(|axis|m.shown_span(axis));
 let v=m.shown_volume(0.);let a=m.shown_area(0.);let ([x,y,z],ce)=m.shown_centre(0.);
 writeln!(out,"{id}\tbuilt\t\t{}\t{}\t{}\t{}\t{x}\t{y}\t{z}\t{tv}\t{ta}\t{tc}\t{fv}\t{fa}\t{sz:?}\t{form}\t{}\t{}\t{ce}",m.volume,m.area,v.value,a.value,v.error,a.error).unwrap();
 }
 }
 }
 }
 };
 run("single",1,30.,"round",0.3,0,0.05,"fillet");
 run("single",1,30.,"round",0.3,0,0.12,"fillet");
 run("single",3,5.,"tube",0.1,0,0.05,"fillet");
 run("single",3,5.,"tube",0.1,0,0.12,"fillet");
 run("single",4,5.,"round",0.3,0,0.05,"fillet");
 run("single",4,5.,"round",0.3,0,0.12,"fillet");
 run("single",4,15.,"tube",0.3,0,0.05,"fillet");
 run("single",5,15.,"round",0.5,0,0.05,"fillet");
 run("single",8,5.,"tube",0.5,0,0.05,"fillet");
 run("single",8,5.,"tube",0.5,0,0.12,"fillet");
 run("single",9,5.,"round",0.1,0,0.05,"fillet");
 run("single",9,5.,"round",0.1,0,0.12,"fillet");
 run("single",13,5.,"tube",0.3,0,0.05,"fillet");
 run("single",14,5.,"round",0.5,0,0.05,"fillet");
 run("single",18,5.,"tube",0.1,0,0.05,"fillet");
 run("single",18,5.,"tube",0.1,0,0.12,"fillet");
 run("single",24,5.,"round",0.1,0,0.05,"fillet");
 run("single",24,5.,"round",0.1,0,0.12,"fillet");
 run("single",33,5.,"tube",0.1,0,0.05,"fillet");
 run("single",33,5.,"tube",0.1,0,0.12,"fillet");
 run("single",39,5.,"round",0.1,0,0.05,"fillet");
 run("single",39,5.,"round",0.1,0,0.12,"fillet");
 run("replay",6,5.,"round",0.5,0,0.05,"fillet");
 run("replay",6,5.,"round",0.5,0,0.12,"fillet");
 run("replay",5,15.,"round",0.3,0,0.05,"fillet");
 run("replay",5,5.,"round",0.3,0,0.05,"fillet");
 run("replay",5,5.,"round",0.3,0,0.12,"fillet");
 run("replay",5,5.,"round",0.5,0,0.05,"fillet");
 run("replay",5,5.,"round",0.5,0,0.12,"fillet");
 run("single",150,5.,"tube",0.1,0,0.05,"fillet");
 run("single",2,100.,"round",0.5,0,0.05,"fillet");
 run("chain",90,5.,"round",0.5,2,0.12,"fillet");
 run("single",1,5.,"square",0.1,0,0.05,"fillet");
 run("chain",90,5.,"square",0.3333333333333333,2,0.12,"fillet");
 run("single",1,200.,"in",0.5,0,0.05,"fillet");
 run("single",1,200.,"in",0.5,0,0.12,"fillet");
 run("single",1,15.,"out",0.1,0,0.05,"fillet");
 run("single",1,15.,"out",0.1,0,0.12,"fillet");
 run("single",1,100.,"tube",0.3,0,0.05,"fillet");
 run("single",1,100.,"tube",0.3,0,0.12,"fillet");
 run("single",1,30.,"round",0.3,0,0.05,"chamfer");
 run("chain",90,5.,"round",0.5,2,0.12,"chamfer");
 run("single",1,5.,"square",0.1,0,0.05,"chamfer");
 run("chain",90,5.,"square",0.3333333333333333,2,0.12,"chamfer");
 run("single",1,200.,"in",0.5,0,0.05,"chamfer");
 run("single",1,200.,"in",0.5,0,0.12,"chamfer");
 run("single",1,15.,"out",0.1,0,0.05,"chamfer");
 run("single",1,15.,"out",0.1,0,0.12,"chamfer");
 run("single",1,100.,"tube",0.3,0,0.05,"chamfer");
 run("single",1,100.,"tube",0.3,0,0.12,"chamfer");
}
