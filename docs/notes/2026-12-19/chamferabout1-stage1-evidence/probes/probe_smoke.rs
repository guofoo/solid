use solid_engine::{BoolMode, Engine, MeshEngine, Solid, shown_step};

fn show_number(v: f64) -> String {
    if v.abs() < solid_engine::SMALLEST_LENGTH { return "0".into(); }
    let text = if v.abs() < 0.0005 { format!("{v:.6}") } else { format!("{v:.3}") };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn main() {
    // Fault 1: Cube [0,20]^3, Fillet R=2 at (10,0,20), Chamfer Size=2 at (20,10,20)
    let cube = Solid::Placed {
        solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
        position: [10., 10., 10.],
        rotation: [0., 0., 0.],
    };
    let filleted = Solid::Fillet {
        solid: Box::new(cube),
        radius: 2.0,
        edges: vec![[10., 0., 20.]],
    };
    let chamfered = Solid::Chamfer {
        solid: Box::new(filleted),
        size: 2.0,
        edges: vec![[20., 10., 20.]],
    };

    let mut eng = MeshEngine::new();
    let m = eng.build(&chamfered).unwrap();
    let sv = m.shown_volume(0.);
    let corner_dist = m.face_triangles().flat_map(|(_, tri)| tri)
        .map(|p| ((p[0]-20.).powi(2) + (p[1]-20.).powi(2) + (p[2]-20.).powi(2)).sqrt())
        .fold(f64::INFINITY, f64::min);
    println!("FAULT1 exact={} raw={:.6} shown_val={:.6} err={:.6} step={} written='{}' reason={:?} corner_20_20_20_dist={:.6}",
        m.exact, m.volume, sv.value, sv.error, shown_step(sv.error),
        if m.exact { show_number(sv.shown()) } else { format!("about {}", show_number(sv.shown())) },
        m.approximation_reason(), corner_dist);

    // Fault 2: Cylinder along Y (R=20, L=40) cut flat at x <= 5, Chamfer Size=8 at (5, 0, sqrt(375))
    let cyl = Solid::Cylinder { radius: 20., top_radius: 20., height: 40. };
    let cutter = Solid::Placed {
        solid: Box::new(Solid::Box { size: [40., 60., 60.] }),
        position: [25., 0., 0.], // x from 5 to 45
        rotation: [0., 0., 0.],
    };
    let cut_cyl = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(cyl),
        tools: vec![cutter],
    };
    let r = (400.0_f64 - 25.0).sqrt();
    let cyl_chamfer = Solid::Chamfer {
        solid: Box::new(cut_cyl),
        size: 8.0,
        edges: vec![[5.0, 0.0, r]],
    };
    let m_ex = eng.build(&cyl_chamfer).unwrap();
    let sv_ex = m_ex.shown_volume(0.);
    let mut mesh_eng = MeshEngine::mesh_only();
    let m_tr = mesh_eng.build(&cyl_chamfer).unwrap();
    let sv_tr = m_tr.shown_volume(0.);
    println!("FAULT2_EXACT exact={} raw={:.6} shown_val={:.6} err={:.6} step={} written='{}' reason={:?}",
        m_ex.exact, m_ex.volume, sv_ex.value, sv_ex.error, shown_step(sv_ex.error),
        if m_ex.exact { show_number(sv_ex.shown()) } else { format!("about {}", show_number(sv_ex.shown())) },
        m_ex.approximation_reason());
    println!("FAULT2_MESH  exact={} raw={:.6} shown_val={:.6} err={:.6} step={} written='{}' reason={:?}",
        m_tr.exact, m_tr.volume, sv_tr.value, sv_tr.error, shown_step(sv_tr.error),
        if m_tr.exact { show_number(sv_tr.shown()) } else { format!("about {}", show_number(sv_tr.shown())) },
        m_tr.approximation_reason());
}
