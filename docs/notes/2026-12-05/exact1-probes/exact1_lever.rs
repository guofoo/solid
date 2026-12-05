//! exact1 probe (private copy only): the engine's lever at boss radius 16.5 (reviewer U's p07),
//! what it hands the kernel, and the volumes it reads at several accuracies.
use solid_engine::{integrate_exact, DisplayWorker, Job, Solid, P3};
use solid_model::Document;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn root() -> std::path::PathBuf { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }
fn wait() -> Duration { Duration::from_secs(std::fs::read_to_string(root().join("tools/gate/hang-seconds")).unwrap().trim().parse().unwrap()) }

fn window_volume(solid: Solid) -> Result<(bool, f64), String> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(14, solid)] });
    let deadline = Instant::now() + wait();
    loop {
        while let Some((mut built, last)) = worker.poll() {
            if !last { continue; }
            return built.bodies.pop().unwrap().1.map(|m| (m.exact, m.volume)).map_err(|e| e.message);
        }
        if let Some(error) = worker.take_failure() { panic!("{error}"); }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("waiting for the final body");
    }
}
fn large(d: f64, r: f64, t: f64, half: f64) -> P3 {
    let a = 0.5 * ((r - 10.) / d).acos();
    [r * a.cos(), t / 2., half * r * a.sin()]
}

#[test]
fn lever_16_5() {
    let text = std::fs::read_to_string(root().join("docs/notes/2026-12-04/by-hand-9/parts/lever-built.solid")).unwrap();
    let radii: Vec<f64> = std::env::var("EXACT1_R").map_or(vec![16.5], |s| s.split(',').map(|x| x.parse().unwrap()).collect());
    for r in radii {
        let mut d = Document::from_json(&text).unwrap();
        d.sketch_set_dimension(1, 18, 100.).unwrap();
        d.sketch_set_dimension(1, 3, r).unwrap();
        d.sketch_set_dimension(3, 4, 2. * r).unwrap();
        assert!(d.set_extrude(2, 8., true));
        if std::env::var("EXACT1_TIGHT").is_ok() {
            for (id, _, _, held) in d.exact1_sketches() {
                if let Ok(s) = held.exact1_solve_on(Some(0.), 100) { d.exact1_set_pose(id, &s.points, &s.radii); }
            }
        }
        if let Ok(b) = std::env::var("EXACT1_BOSS") {
            let v: Vec<f64> = b.split(',').map(|x| x.parse().unwrap()).collect();
            d.exact1_set_pose(3, &[(4, [v[0], v[1]])], &[]);
        }
        if std::env::var("EXACT1_WEB").is_ok() {
            let (r1, r2, dd) = (r, 10f64, 100f64);
            let sa = (r1 - r2) / dd; let ca = (1. - sa * sa).sqrt();
            d.exact1_set_pose(1, &[(1, [0., 0.]), (3, [dd, 0.]), (6, [r1 * sa, r1 * ca]), (9, [r1 * sa, -r1 * ca]), (7, [dd + r2 * sa, r2 * ca]), (8, [dd + r2 * sa, -r2 * ca])], &[]);
        }
        for (id, name, plain, _) in d.exact1_sketches() {
            if std::env::var("EXACT1_QUIET").is_ok() { continue; }
            println!("SKETCH {id} {name}");
            for (p, at) in &plain.points { println!("  point {p} {:?} {:?}", at[0], at[1]); }
            for (c, cv) in &plain.curves { println!("  curve {c} {cv:?}"); }
        }
        let union = d.tagged_solid_of(5).unwrap();
        if std::env::var("EXACT1_QUIET").is_err() { println!("UNION SOLID {union:?}"); }
        let fillet = Solid::Fillet { solid: Box::new(union.clone()), radius: 3., edges: vec![large(100., r, 8., 1.)] };
        for (label, s) in [("union", union.clone()), ("fillet", fillet.clone())] {
            match integrate_exact(&s, vec![1e-9, 1e-11, 1e-12]) {
                Ok(v) => for (acc, (vol, area, _)) in [1e-9, 1e-11, 1e-12].iter().zip(v) { println!("R {r} {label} integrate accuracy {acc:e}: volume {vol:.9} area {area:.9}"); },
                Err(e) => println!("R {r} {label} integrate: {e}"),
            }
            println!("R {r} {label} window: {:?}", window_volume(s));
        }
    }
}

/// Reviewer U's ten lever files: Fillet 1 (item 6) and Union 1 (item 5) as stored, and with every
/// sketch solved on (EXACT1_TOL, default 1e-16) where that pose is no worse and still accepted.
#[test]
fn lever_files() {
    let tol: f64 = std::env::var("EXACT1_TOL").map_or(1e-16, |s| s.parse().unwrap());
    let mut files: Vec<_> = std::fs::read_dir("/private/tmp/claude-501/s/283008210176/scratchpad/reviewU/kernel").unwrap()
        .map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "solid")).collect();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for tight in [false, true] {
            let mut d = Document::from_json(&text).unwrap();
            let mut moved = 0usize;
            if tight {
                for (id, _, _, held) in d.exact1_sketches() {
                    let stored = held.exact1_rows().unwrap().iter().map(|r| r.off).fold(0f64, f64::max);
                    if let Ok(s) = held.exact1_solve_on(Some(tol), 100) {
                        let worst = s.rows.iter().map(|r| r.off).fold(0f64, f64::max);
                        if worst <= stored.max(1e-6) && worst <= 1e-6 { d.exact1_set_pose(id, &s.points, &s.radii); moved += 1; }
                    }
                }
            }
            if std::env::var("EXACT1_B").is_ok() {
                // equalities by construction, simulated: the coincident centres take the fixed origin's numbers
                d.exact1_set_pose(1, &[(1, [0., 0.])], &[]);
                d.exact1_set_pose(3, &[(4, [0., 0.])], &[]);
            }
            let union = window_volume(d.tagged_solid_of(5).unwrap());
            let fillet = window_volume(d.tagged_solid_of(6).unwrap());
            println!("LEVER {} {} sketches-moved {moved}: union {union:?} fillet {fillet:?}", f.file_name().unwrap().to_string_lossy(), if tight { "solved-on" } else { "stored" });
        }
    }
}
