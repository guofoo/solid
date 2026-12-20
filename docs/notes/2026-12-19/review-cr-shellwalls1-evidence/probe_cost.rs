use solid_engine::{Engine, FacePick, MeshEngine, Outline, Plane, Profile, Segment, Solid};
use std::f64::consts::PI;

fn poly_profile(pts: &[[f64; 2]]) -> Profile {
    Profile {
        outlines: vec![Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }],
    }
}

fn comb40_solid() -> Solid {
    // 40 teeth: tooth width 6, gap 4, pitch 10 -> total width 396; spine height 10, tooth height 15 (total 25), Z=20
    let mut pts = vec![[0., 0.], [396., 0.], [396., 25.]];
    for k in (0..40).rev() {
        let x0 = (k * 10) as f64;
        let x1 = x0 + 6.0;
        if k < 39 {
            pts.push([x1, 10.]);
            pts.push([x1, 25.]);
        }
        pts.push([x0, 25.]);
        if k > 0 {
            pts.push([x0, 10.]);
        }
    }
    let comb = Solid::Extrude {
        profile: poly_profile(&pts),
        plane: Plane::Xy,
        height: 20.,
        both: true,
    };
    Solid::Shell {
        solid: Box::new(comb),
        thickness: 1.5,
        open: vec![FacePick {
            point: [198., 5., 10.],
            normal: [0., 0., 1.],
        }],
    }
}

fn prism_solid(sides: usize) -> Solid {
    let pts: Vec<[f64; 2]> = (0..sides)
        .map(|i| {
            let a = 2.0 * PI * (i as f64) / (sides as f64);
            [30.0 * a.cos(), 30.0 * a.sin()]
        })
        .collect();
    let p = Solid::Extrude {
        profile: poly_profile(&pts),
        plane: Plane::Xy,
        height: 40.,
        both: true,
    };
    Solid::Shell {
        solid: Box::new(p),
        thickness: 1.5,
        open: vec![FacePick {
            point: [0., 0., 20.],
            normal: [0., 0., 1.],
        }],
    }
}

#[test]
fn cost_comb40_for_command() {
    let solid = comb40_solid();
    let mut eng = MeshEngine::for_command();
    let m = eng.build(&solid).unwrap();
    println!("comb40 for_command: ex={} v={:.3} tris={}", m.exact, m.volume, m.indices.len() / 3);
}

#[test]
fn cost_prism32_for_command() {
    let solid = prism_solid(32);
    let mut eng = MeshEngine::for_command();
    let m = eng.build(&solid).unwrap();
    println!("prism32 for_command: ex={} v={:.3} tris={}", m.exact, m.volume, m.indices.len() / 3);
}

#[test]
fn cost_prism30_for_command() {
    let solid = prism_solid(30);
    let mut eng = MeshEngine::for_command();
    let m = eng.build(&solid).unwrap();
    println!("prism30 for_command: ex={} v={:.3} tris={}", m.exact, m.volume, m.indices.len() / 3);
}

#[test]
fn cost_comb40_mesh_only() {
    let solid = comb40_solid();
    let mut eng = MeshEngine::mesh_only();
    let m = eng.build(&solid).unwrap();
    println!("comb40 mesh_only: ex={} v={:.3} tris={}", m.exact, m.volume, m.indices.len() / 3);
}

#[test]
fn cost_prism32_mesh_only() {
    let solid = prism_solid(32);
    let mut eng = MeshEngine::mesh_only();
    let m = eng.build(&solid).unwrap();
    println!("prism32 mesh_only: ex={} v={:.3} tris={}", m.exact, m.volume, m.indices.len() / 3);
}

#[test]
fn cost_prism30_mesh_only() {
    let solid = prism_solid(30);
    let mut eng = MeshEngine::mesh_only();
    let m = eng.build(&solid).unwrap();
    println!("prism30 mesh_only: ex={} v={:.3} tris={}", m.exact, m.volume, m.indices.len() / 3);
}
