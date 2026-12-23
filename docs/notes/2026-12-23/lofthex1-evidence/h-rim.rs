use solid_engine::{FacePick,MeshEngine,Outline,Plane,Profile,ProfileSection,Segment,SketchFrame,Solid,P2};
fn sec(z: f64, pts: &[P2]) -> ProfileSection {
    let outline = Outline::Path {
        start: pts[0],
        segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
    };
    ProfileSection {
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [0., 0., z],
            rotation: [0.; 3],
        },
        profile: Profile {
            outlines: vec![outline],
        },
    }
}
fn reg_poly(n: usize, r: f64, c: P2) -> Vec<P2> {
    (0..n).map(|k| {
        let a = k as f64 * std::f64::consts::TAU / n as f64;
        [c[0] + r * a.cos(), c[1] + r * a.sin()]
    }).collect()
}
#[test]
fn rim() {
 for (r,t) in [(vec![(0.,22.,0.,0.),(26.,14.,7.,-4.)],0.5),(vec![(0.,20.,0.,0.),(12.,26.,4.,0.),(24.,16.,8.,0.)],2.)] {
 for f in [1.,0.] {
 let &(h,_,x,y)=r.last().unwrap();
 let recipe=Solid::Shell{solid:Box::new(Solid::Loft{sections:r.iter().map(|&(z,r,x,y)|sec(z,&reg_poly(6,r,[x*f,y*f]))).collect()}),thickness:t,open:vec![FacePick{point:[x*f,y*f,h],normal:[0.,0.,1.]}]};
 let m=MeshEngine::new().build_within(&recipe,std::time::Duration::from_secs(120)).unwrap();
 for z in [h-0.1,h/2.,h-6.] {
 let &(z0,r0,x0,y0)=&r[r.len()-2];let r1=r.last().unwrap().1;
 for k in 0..6 {
 let (v,u)=((k as f64+0.5)*std::f64::consts::TAU/6.).sin_cos();
 let a=3f64.sqrt()/2.;
 let slope=((r1-r0)*a+f*((x-x0)*u+(y-y0)*v))/(h-z0);
 let w=(z-z0)/(h-z0);let center=[f*(x0+(x-x0)*w),f*(y0+(y-y0)*w)];
 let radius=a*(r0+(r1-r0)*w);
 let mut hits=vec![];
 for (_,tri) in m.face_triangles(){
 let q=tri.map(|[x,y,h]|[(x-center[0])*u+(y-center[1])*v,(y-center[1])*u-(x-center[0])*v,h-z]);
 let d=[0,1,2].map(|i|q[i][1]*q[(i+1)%3][2]-q[i][2]*q[(i+1)%3][1]);
 let den=d.iter().sum::<f64>();
 if den.abs()>1e-14 && d.iter().all(|x|x/den>=-1e-8) {
 let dist=(0..3).map(|i|q[i][0]*d[(i+1)%3]/den).sum::<f64>();
 if dist>0. { hits.push(dist); }
 }
 }
 hits.sort_by(f64::total_cmp);
 eprintln!("RIM\t{h}\t{f}\t{t}\t{z}\t{k}\t{slope}\t{}\t{}\t{}\t{}",(radius-hits[0])/slope.hypot(1.),(radius-hits.last().unwrap()).abs(),m.volume,m.area);
 }
 }
 }
 }
}
