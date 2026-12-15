use solid_engine::{DisplayWorker, Job, Mesh, MeshEngine};
use solid_model::{Document, Kind};
use std::{sync::{Arc, mpsc}, time::{Duration, Instant}};
const WAIT: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
fn build(doc: &Document, id: u64) -> Result<Arc<Mesh>, String> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(id, doc.tagged_solid_of(id).unwrap())] });
    let deadline = Instant::now() + WAIT;
    loop {
        while let Some((mut built, last)) = worker.poll() {
            if last && built.revision == 1 { return built.bodies.pop().unwrap().1.map_err(|e| e.message); }
        }
        if let Some(error) = worker.take_failure() { panic!("building row {id}: {error}"); }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|_| panic!("waiting for the final body of row {id}"));
    }
}
type Point=[f64;3];
fn diff(a:Point,b:Point)->Point{std::array::from_fn(|i|a[i]-b[i])}
fn dot(a:Point,b:Point)->f64{(0..3).map(|i|a[i]*b[i]).sum()}
fn gap(mesh:&Mesh,p:Point)->f64{
    mesh.edges.iter().map(|&[a,b]|{
        let a=a.map(f64::from);
        let v=diff(b.map(f64::from),a);
        let u=diff(p,a);
        let s=(dot(u,v)/dot(v,v).max(1e-20)).clamp(0.,1.);
        let d=diff(u,v.map(|x|x*s));
        dot(d,d).sqrt()
    }).fold(f64::INFINITY,f64::min)
}
#[test]
fn inspect_gaps(){
    let root=std::path::Path::new(env!("REVIEW")).join("parts");
    for tag in ["same","both","solo","twin","mirror","fork","nose0","nose0.02","nose1","nose2.95","nose3.05","nose4"] {
        for tool in ["Fillet","Chamfer"]{
            let file=root.join(format!("{tag}-{tool}.solid"));
            let doc=Document::from_json(&std::fs::read_to_string(file).unwrap()).unwrap();
            let id=doc.items().iter().map(|i|i.id).max().unwrap();
            let mesh=build(&doc,id).unwrap();
            let mut points=vec![];
            if tag=="fork" {
                points.extend([[-16.,7.,24.],[20.,7.,24.],[5.,7.,8.],[5.+8./2f64.sqrt(),7.,16.+8./2f64.sqrt()],[0.,7.,-24.]]);
            }else if tag.starts_with("nose")||tag=="solo" {
                let angle=tag.strip_prefix("nose").unwrap_or("0").parse::<f64>().unwrap().to_radians();
                let x=9.+17.5*angle.tan();
                points.extend([[x,12.,-17.5],[0.,12.,-44.],[-x,12.,-17.5],[0.,12.,0.]]);
            }else{
                for y in [12.,0.]{points.extend([[0.,y,9.],[36.,y,0.],[0.,y,-9.],[-36.,y,0.]]);}
            }
            let gaps:Vec<_>=points.into_iter().map(|p|gap(&mesh,p)).collect();
            eprintln!("GAPS {tag} {tool} exact={} V={:.6} {:.4?}",mesh.exact,mesh.volume,gaps);
        }
    }
}
