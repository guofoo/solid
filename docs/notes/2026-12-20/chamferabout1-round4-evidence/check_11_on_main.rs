use solid_engine::{Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid, P3};
use std::collections::HashMap;
use std::f64::consts::PI;

fn sub(a: P3, b: P3) -> P3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: P3, b: P3) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn nm(m: &Mesh) -> usize {
    let mut ec: HashMap<([i64;3],[i64;3]), i32> = HashMap::new();
    let k = |p: P3| [(p[0]*1e5).round() as i64, (p[1]*1e5).round() as i64, (p[2]*1e5).round() as i64];
    for (_, [a,b,c]) in m.face_triangles() {
        for (u,v) in [(k(a),k(b)),(k(b),k(c)),(k(c),k(a))] {
            if u==v { continue; }
            let (ek, s) = if u<v {((u,v),1)} else {((v,u),-1)};
            *ec.entry(ek).or_insert(0) += s;
        }
    }
    ec.values().filter(|&&v| v!=0).count()
}
fn dist_p(m: &Mesh, p: P3) -> f64 {
    let mut best = f64::INFINITY;
    for (_, [a,b,c]) in m.face_triangles() {
        for q in [a,b,c] { best = best.min(dot(sub(p,q),sub(p,q)).sqrt()); }
        let ab = sub(b,a); let ac = sub(c,a); let ap = sub(p,a);
        let d1=dot(ab,ap); let d2=dot(ac,ap);
        if d1<=0. && d2<=0. { best=best.min(dot(ap,ap).sqrt()); continue; }
        let bp=sub(p,b); let d3=dot(ab,bp); let d4=dot(ac,bp);
        if d3>=0. && d4<=d3 { best=best.min(dot(bp,bp).sqrt()); continue; }
        let vc=d1*d4-d3*d2;
        if vc<=0. && d1>=0. && d3<=0. { let v=d1/(d1-d3); let q=[a[0]+v*ab[0],a[1]+v*ab[1],a[2]+v*ab[2]]; best=best.min(dot(sub(p,q),sub(p,q)).sqrt()); continue; }
        let cp=sub(p,c); let d5=dot(ab,cp); let d6=dot(ac,cp);
        if d6>=0. && d5<=d6 { best=best.min(dot(cp,cp).sqrt()); continue; }
        let vb=d5*d2-d1*d6;
        if vb<=0. && d2>=0. && d6<=0. { let w=d2/(d2-d6); let q=[a[0]+w*ac[0],a[1]+w*ac[1],a[2]+w*ac[2]]; best=best.min(dot(sub(p,q),sub(p,q)).sqrt()); continue; }
        let va=d3*d6-d5*d4;
        if va<=0. && (d4-d3)>=0. && (d5-d6)>=0. { let w=(d4-d3)/((d4-d3)+(d5-d6)); let q=[b[0]+w*(c[0]-b[0]),b[1]+w*(c[1]-b[1]),b[2]+w*(c[2]-b[2])]; best=best.min(dot(sub(p,q),sub(p,q)).sqrt()); continue; }
        let den=1./(va+vb+vc); let v=vb*den; let w=vc*den;
        let q=[a[0]+ab[0]*v+ac[0]*w, a[1]+ab[1]*v+ac[1]*w, a[2]+ab[2]*v+ac[2]*w];
        best=best.min(dot(sub(p,q),sub(p,q)).sqrt());
    }
    best
}
fn main() {
    let mut eng = MeshEngine::mesh_only();
    let mut pts = Vec::new();
    for i in 0..3 { let th = 2.*PI*(i as f64)/3.; pts.push([20.*th.cos(), 20.*th.sin()]); }
    let p3 = Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Path { start: pts[0], segments: vec![Segment::Line{to:pts[1]}, Segment::Line{to:pts[2]}, Segment::Line{to:pts[0]}] }] },
        plane: Plane::Xy, height: 20., both: false,
    };
    let sec = |z: f64, w: f64| ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0.,0.,z], rotation: [0.;3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [w,w] }] },
    };
    let loft = Solid::Loft { sections: vec![sec(0.,20.), sec(10.,16.), sec(20.,12.)] };
    for (name, st, pick, s) in [
        ("prism120 F 1e-6", &p3, [20.,0.,10.], 1e-6),
        ("prism120 F 1e-5", &p3, [20.,0.,10.], 1e-5),
        ("loft_side F 1e-7", &loft, [9.,9.,5.], 1e-7),
    ] {
        for (pn, d) in [("origin",[0.,0.,0.]), ("1e5",[1e5,1e5,1e5]), ("mix",[-3e4,7e4,1e3])] {
            let ms = if d==[0.;3] { st.clone() } else { Solid::Placed{solid:Box::new(st.clone()), position:d, rotation:[0.;3]} };
            let mp = [pick[0]+d[0], pick[1]+d[1], pick[2]+d[2]];
            let m = eng.build(&Solid::Fillet{solid:Box::new(ms), radius:s, edges:vec![mp]}).unwrap();
            println!("{name:18} {pn:6}: nm={} dist={:.3e} vol={:.4}", nm(&m), dist_p(&m, mp), m.volume);
        }
    }
}
