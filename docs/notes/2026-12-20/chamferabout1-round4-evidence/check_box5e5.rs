use solid_engine::{Engine, MeshEngine, Solid, P3};
fn sub(a: P3, b: P3) -> P3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: P3, b: P3) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn main() {
    let mut eng = MeshEngine::mesh_only();
    let d = [-3e4_f64, 7e4, 1e3];
    let bx = Solid::Placed { solid: Box::new(Solid::Placed { solid: Box::new(Solid::Box { size: [20., 20., 20.] }), position: [10., 10., 10.], rotation: [0.; 3] }), position: d, rotation: [0.; 3] };
    let pick = [10. + d[0], 20. + d[1], 20. + d[2]];
    let feat = Solid::Chamfer { solid: Box::new(bx), size: 5e-5, edges: vec![pick] };
    let m = eng.build(&feat).unwrap();
    let mut best = f64::INFINITY;
    for (_, [a, b, c]) in m.face_triangles() {
        let ab = sub(b,a); let ac = sub(c,a); let ap = sub(pick,a);
        let d1=dot(ab,ap); let d2=dot(ac,ap);
        let q = if d1<=0. && d2<=0. { a } else {
            let bp=sub(pick,b); let d3=dot(ab,bp); let d4=dot(ac,bp);
            if d3>=0. && d4<=d3 { b } else {
                let vc=d1*d4-d3*d2;
                if vc<=0. && d1>=0. && d3<=0. { let v=d1/(d1-d3); [a[0]+v*ab[0],a[1]+v*ab[1],a[2]+v*ab[2]] } else {
                    let cp=sub(pick,c); let d5=dot(ab,cp); let d6=dot(ac,cp);
                    if d6>=0. && d5<=d6 { c } else {
                        let vb=d5*d2-d1*d6;
                        if vb<=0. && d2>=0. && d6<=0. { let w=d2/(d2-d6); [a[0]+w*ac[0],a[1]+w*ac[1],a[2]+w*ac[2]] } else {
                            let va=d3*d6-d5*d4;
                            if va<=0. && (d4-d3)>=0. && (d5-d6)>=0. { let w=(d4-d3)/((d4-d3)+(d5-d6)); [b[0]+w*(c[0]-b[0]),b[1]+w*(c[1]-b[1]),b[2]+w*(c[2]-b[2])] } else {
                                let den=1./(va+vb+vc); let v=vb*den; let w=vc*den;
                                [a[0]+ab[0]*v+ac[0]*w, a[1]+ab[1]*v+ac[1]*w, a[2]+ab[2]*v+ac[2]*w]
                            }
                        }
                    }
                }
            }
        };
        best = best.min(dot(sub(pick, q), sub(pick, q)).sqrt());
    }
    println!("main box20 Chamfer 5e-5 at (-3e4,7e4,1e3): tris={} vol={:.9} pick_dist={:.3e}", m.face_triangles().count(), m.volume, best);
}
