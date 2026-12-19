//! Review BY's engine probes (not part of the branch): printed rows.
use solid_engine::*;
use std::time::Duration;

fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

fn wedge_solid(angle_deg: f64, side: f64, height: f64) -> Solid {
    let rad = angle_deg.to_radians();
    let p1 = [side, 0.0];
    let p2 = [side + side * rad.cos(), side * rad.sin()];
    let p3 = [side * rad.cos(), side * rad.sin()];
    let outline = Outline::Path { start: [0.0, 0.0], segments: [p1, p2, p3, [0.0, 0.0]].into_iter().map(|to| Segment::Line { to }).collect() };
    Solid::Extrude { profile: Profile { outlines: vec![outline] }, plane: Plane::Xz, height, both: false }
}

fn say(eng: &mut MeshEngine, label: &str, s: &Solid) {
    match eng.build_within(s, hang()) {
        Ok(b) => {
            let shown = b.shown_volume(0.0);
            println!("ROW\t{label}\texact={} volume={:.9} shown={:.6}+-{:.6} reason={:?}", b.exact, b.volume, shown.value, shown.error, b.approximation_reason());
        }
        Err(e) => println!("ROW\t{label}\tERR {}", e.message),
    }
}

fn alias_step(peak: f64, centre: f64, half: f64) -> String {
    use std::fmt::Write;
    let n = 18usize;
    let ctrl_y:Vec<_>=(0..n).map(|i|128.*i as f64/17.).collect();
    let extra: [f64;18]=[0.0, 9.276560300866516, -44.16995213141997, 131.90868386064258, -299.7919732816852, 554.7498706980767, -863.429667087901, 1150.5181942182649, -1325.222483686235, 1325.2224836863556, -1150.5181942179483, 863.4296670881497, -554.7498706981563, 299.79197328120364, -131.9086838088852, 44.16995216592488, -9.276560082940755, 0.0];
    let mut out = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('bumped prism test'),'2;1');\n\
         FILE_NAME('','2026-12-18T00:00:00',(''),(''),'test','test','');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n",
    );
    let mut next = 1usize;
    let mut emit = |body: &str| -> usize {
        let id = next;
        next += 1;
        let _ = writeln!(out, "#{id}={body};");
        id
    };

    // 4 corner control-point columns: (-,-), (+,-), (+,+), (-,+) in (x, z)
    let signs: [[f64; 2]; 4] = [[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]];
    let mut cols: [Vec<usize>; 4] = std::array::from_fn(|_| Vec::with_capacity(n));
    for c in 0..4 {
        for i in 0..n {
            let x = signs[c][0];
            let y = ctrl_y[i];
            let z = signs[c][1]+if c==3{peak*extra[i]}else{0.};
            cols[c].push(emit(&format!("CARTESIAN_POINT('',({x:.15},{y:.15},{z:.15}))")));
        }
    }

    // 8 corner vertices: bottom 0..4 (y = 0), top 4..8 (y = 128)
    let mut bot_v = [0usize; 4];
    let mut top_v = [0usize; 4];
    for c in 0..4 {
        bot_v[c] = emit(&format!("VERTEX_POINT('',#{})", cols[c][0]));
        top_v[c] = emit(&format!("VERTEX_POINT('',#{})", cols[c][n - 1]));
    }

    let mults="18,18";let uknots="0.,1.";
    let id_list = |ids: &[usize]| ids.iter().map(|id| format!("#{id}")).collect::<Vec<_>>().join(",");

    // 4 vertical cubic B-spline edges going bottom -> top
    let mut v_edge = [0usize; 4];
    for c in 0..4 {
        let crv = emit(&format!(
            "B_SPLINE_CURVE_WITH_KNOTS('',17,({}),.UNSPECIFIED.,.F.,.F.,({mults}),({uknots}),.UNSPECIFIED.)",
            id_list(&cols[c])
        ));
        v_edge[c] = emit(&format!("EDGE_CURVE('',#{},#{},#{crv},.T.)", bot_v[c], top_v[c]));
    }

    // Bottom (y=0) and top (y=128) line edges around the square
    let dirs_xz: [[f64; 3]; 4] = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]];
    let mut bot_e = [0usize; 4];
    let mut top_e = [0usize; 4];
    for c in 0..4 {
        let nxt = (c + 1) % 4;
        let d = emit(&format!("DIRECTION('',({},{},{}))", dirs_xz[c][0], dirs_xz[c][1], dirs_xz[c][2]));
        let vec_id = emit(&format!("VECTOR('',#{d},1.)"));
        let bl = emit(&format!("LINE('',#{},#{vec_id})", cols[c][0]));
        bot_e[c] = emit(&format!("EDGE_CURVE('',#{},#{},#{bl},.T.)", bot_v[c], bot_v[nxt]));
        let tl = emit(&format!("LINE('',#{},#{vec_id})", cols[c][n - 1]));
        top_e[c] = emit(&format!("EDGE_CURVE('',#{},#{},#{tl},.T.)", top_v[c], top_v[nxt]));
    }

    let mut faces = Vec::with_capacity(6);
    // 4 B-spline side faces: side c runs u from col[(c+1)%4] to col[c], v from y=0 to y=128.
    for c in 0..4 {
        let nxt = (c + 1) % 4;
        let surf = emit(&format!(
            "B_SPLINE_SURFACE_WITH_KNOTS('',1,17,(({}),({})),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),({mults}),(0.,1.),({uknots}),.UNSPECIFIED.)",
            id_list(&cols[nxt]),
            id_list(&cols[c])
        ));
        let oe0 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.F.)", bot_e[c]));
        let oe1 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.T.)", v_edge[c]));
        let oe2 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.T.)", top_e[c]));
        let oe3 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.F.)", v_edge[nxt]));
        let lp = emit(&format!("EDGE_LOOP('',(#{oe0},#{oe1},#{oe2},#{oe3}))"));
        let fb = emit(&format!("FACE_OUTER_BOUND('',#{lp},.T.)"));
        faces.push(emit(&format!("ADVANCED_FACE('',(#{fb}),#{surf},.T.)")));
    }

    // Bottom plane (y = 0, outward normal (0, -1, 0))
    let p_bot = emit("CARTESIAN_POINT('',(0.,0.,0.))");
    let n_bot = emit("DIRECTION('',(0.,-1.,0.))");
    let ref_x = emit("DIRECTION('',(1.,0.,0.))");
    let ax_bot = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_bot},#{n_bot},#{ref_x})"));
    let pl_bot = emit(&format!("PLANE('',#{ax_bot})"));
    let bot_oes: Vec<usize> = (0..4).map(|c| emit(&format!("ORIENTED_EDGE('',*,*,#{},.T.)", bot_e[c]))).collect();
    let bot_lp = emit(&format!("EDGE_LOOP('',({}))", id_list(&bot_oes)));
    let bot_fb = emit(&format!("FACE_OUTER_BOUND('',#{bot_lp},.T.)"));
    faces.push(emit(&format!("ADVANCED_FACE('',(#{bot_fb}),#{pl_bot},.T.)")));

    // Top plane (y = 128, outward normal (0, +1, 0))
    let p_top = emit("CARTESIAN_POINT('',(0.,128.,0.))");
    let n_top = emit("DIRECTION('',(0.,1.,0.))");
    let ax_top = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_top},#{n_top},#{ref_x})"));
    let pl_top = emit(&format!("PLANE('',#{ax_top})"));
    let top_oes: Vec<usize> = (0..4)
        .rev()
        .map(|c| emit(&format!("ORIENTED_EDGE('',*,*,#{},.F.)", top_e[c])))
        .collect();
    let top_lp = emit(&format!("EDGE_LOOP('',({}))", id_list(&top_oes)));
    let top_fb = emit(&format!("FACE_OUTER_BOUND('',#{top_lp},.T.)"));
    faces.push(emit(&format!("ADVANCED_FACE('',(#{top_fb}),#{pl_top},.T.)")));

    let shell = emit(&format!("CLOSED_SHELL('',({}))", id_list(&faces)));
    let solid = emit(&format!("MANIFOLD_SOLID_BREP('BumpedPrism',#{shell})"));
    let u_len = emit("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.))");
    let u_ang = emit("(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.))");
    let u_sol = emit("(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())");
    let ctx = emit(&format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{u_len},#{u_ang},#{u_sol})) REPRESENTATION_CONTEXT('','3D'))"
    ));
    let rep = emit(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{solid}),#{ctx})"));
    let ac = emit("APPLICATION_CONTEXT('mechanical')");
    let pc = emit(&format!("PRODUCT_CONTEXT('',#{ac},'mechanical')"));
    let prod = emit(&format!("PRODUCT('BumpedPrism','BumpedPrism','',(#{pc}))"));
    let pdf = emit(&format!("PRODUCT_DEFINITION_FORMATION('','',#{prod})"));
    let pdc = emit(&format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{ac},'design')"));
    let pd = emit(&format!("PRODUCT_DEFINITION('design','',#{pdf},#{pdc})"));
    let pds = emit(&format!("PRODUCT_DEFINITION_SHAPE('','',#{pd})"));
    let _ = emit(&format!("SHAPE_DEFINITION_REPRESENTATION(#{pds},#{rep})"));
    out.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    out
}


#[test] fn curved(){
 let mut eng=MeshEngine::new();
 for h in [10.0_f64,-10.,0.]{
 let a=Solid::Boolean{mode:BoolMode::Difference,a:Box::new(Solid::Sphere{radius:20.}),tools:vec![Solid::Placed{solid:Box::new(Solid::Box{size:[160.,100.,160.]}),position:[0.,50.+h,0.],rotation:[0.;3]}]};
 say(&mut eng,&format!("base h {h}"),&a);
 let ch=Solid::Chamfer{solid:Box::new(a),size:2.,edges:vec![[0.,h,(400.-h*h).sqrt()]]};
 say(&mut eng,&format!("ch h {h}"),&ch);
 }}
#[test]fn high(){
 for h in [0.01,0.1,0.5]{
 let txt=alias_step(h,0.,0.);
 std::fs::write(format!("{}/alias{h}.step",std::env::var("P").unwrap()),&txt).unwrap();
 let mut eng=MeshEngine::new();
 match ImportedBody::from_step_source(&txt){
 Ok(b)=>{let a=Solid::Imported(b);say(&mut eng,&format!("base {h}"),&a);
 let ch=Solid::Chamfer{solid:Box::new(a),size:2.,edges:vec![[10.,20.,10.]]};
 say(&mut eng,&format!("ch {h}"),&ch);},
 Err(e)=>println!("import {h} {e}")}}}
