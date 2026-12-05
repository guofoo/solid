//! exact1 probe (private copy only, never committed). Modes by EXACT1_MODE:
//! rows | solve | cpu | tighten. Files listed one per line in EXACT1_LIST (absolute paths).
use solid_engine::{Constraint, Curve, SketchGeometry, P2};
use solid_model::Document;

fn list() -> Vec<String> {
    let path = std::env::var("EXACT1_LIST").expect("EXACT1_LIST");
    std::fs::read_to_string(path).unwrap().lines().filter(|l| !l.trim().is_empty()).map(str::to_owned).collect()
}

fn at(g: &SketchGeometry, p: u32) -> P2 { g.points.iter().find(|r| r.0 == p).unwrap().1 }
fn curve(g: &SketchGeometry, c: u32) -> Curve { g.curves.iter().find(|r| r.0 == c).unwrap().1 }
fn radius(g: &SketchGeometry, c: u32) -> Option<f64> {
    match curve(g, c) {
        Curve::Circle { radius, .. } => Some(radius),
        Curve::Arc { center, start, .. } => { let (o, s) = (at(g, center), at(g, start)); Some((s[0] - o[0]).hypot(s[1] - o[1])) }
        _ => None,
    }
}
fn ends(g: &SketchGeometry, c: u32) -> Option<(u32, u32)> {
    match curve(g, c) { Curve::Line { a, b } => Some((a, b)), _ => None }
}

/// Relations that say two stored numbers are equal; each returns (kind, the two numbers' gap, bitwise equal?).
fn equalities(g: &SketchGeometry) -> Vec<(String, f64, bool)> {
    let mut out = Vec::new();
    let mut eq = |kind: &str, a: f64, b: f64| out.push((kind.to_owned(), (a - b).abs(), a.to_bits() == b.to_bits() || (a == 0. && b == 0.)));
    for &(_, c) in &g.constraints {
        match c {
            Constraint::Coincident(a, b) | Constraint::Distance(a, b, 0.) => {
                let (p, q) = (at(g, a), at(g, b));
                eq("Coincident.x", p[0], q[0]); eq("Coincident.y", p[1], q[1]);
            }
            Constraint::Horizontal(l) => if let Some((a, b)) = ends(g, l) { eq("Horizontal.y", at(g, a)[1], at(g, b)[1]) },
            Constraint::Vertical(l) => if let Some((a, b)) = ends(g, l) { eq("Vertical.x", at(g, a)[0], at(g, b)[0]) },
            Constraint::HorizontalPoints(a, b) => eq("HorizontalPoints.y", at(g, a)[1], at(g, b)[1]),
            Constraint::VerticalPoints(a, b) => eq("VerticalPoints.x", at(g, a)[0], at(g, b)[0]),
            Constraint::Equal(a, b) => {
                if let (Some(r), Some(s)) = (radius(g, a), radius(g, b)) { eq("Equal.radius", r, s) }
                else if let (Some((p, q)), Some((u, v))) = (ends(g, a), ends(g, b)) {
                    let l = |p: P2, q: P2| (p[0] - q[0]).hypot(p[1] - q[1]);
                    eq("Equal.length", l(at(g, p), at(g, q)), l(at(g, u), at(g, v)));
                }
            }
            Constraint::Radius(c, v) => if let Some(r) = radius(g, c) {
                let k = if matches!(curve(g, c), Curve::Arc { .. }) { "Radius(arc)" } else { "Radius(circle)" };
                eq(k, r, v)
            },
            Constraint::Diameter(c, v) => if let Some(r) = radius(g, c) {
                let k = if matches!(curve(g, c), Curve::Arc { .. }) { "Diameter(arc)" } else { "Diameter(circle)" };
                eq(k, r, v * 0.5)
            },
            Constraint::Length(l, v) => if let Some((a, b)) = ends(g, l) {
                let (p, q) = (at(g, a), at(g, b));
                if p[0] == q[0] || p[1] == q[1] { eq("Length(axis-aligned)", (p[0] - q[0]).abs().max((p[1] - q[1]).abs()), v) }
                else { eq("Length(slanted)", (p[0] - q[0]).hypot(p[1] - q[1]), v) }
            },
            Constraint::TranslationX(a, b, v) => eq("TranslationX", at(g, b)[0] - at(g, a)[0], v),
            Constraint::TranslationY(a, b, v) => eq("TranslationY", at(g, b)[1] - at(g, a)[1], v),
            _ => {}
        }
    }
    out
}

#[test]
fn exact1() {
    let mode = std::env::var("EXACT1_MODE").unwrap_or_else(|_| "rows".into());
    let tols: Vec<Option<f64>> = vec![None, Some(1e-11), Some(1e-12), Some(1e-13), Some(1e-14), Some(1e-15), Some(1e-16), Some(0.)];
    let reps: usize = std::env::var("EXACT1_REPS").ok().map_or(1, |s| s.parse().unwrap());
    let cpu_tol: Option<f64> = std::env::var("EXACT1_TOL").ok().map(|s| s.parse().unwrap());
    let out_dir = std::env::var("EXACT1_OUT").ok();
    let mut sketches = 0;
    for file in list() {
        let text = std::fs::read_to_string(&file).unwrap();
        let mut doc = match Document::from_json(&text) {
            Ok(d) => d,
            Err(e) => { println!("FILE\t{file}\tREFUSED\t{e}"); continue; }
        };
        let all = doc.exact1_sketches();
        let mut changes = Vec::new();
        for (id, name, plain, held) in &all {
            sketches += 1;
            let (tol, scale) = held.exact1_options().unwrap_or((f64::NAN, f64::NAN));
            match mode.as_str() {
                "rows" => {
                    println!("SKETCH\t{file}\t{id}\t{name}\t{}\t{}\t{}\t{tol:e}\t{scale}", held.points.len(), plain.constraints.len(), held.constraints.len());
                    match held.exact1_rows() {
                        Ok(rows) => for (i, r) in rows.iter().enumerate() {
                            println!("ROW\t{file}\t{id}\t{i}\t{}\t{}\t{}\t{:e}", r.id.map_or(-1, i64::from), r.kind, r.platform, r.off);
                        },
                        Err(e) => println!("ROWS-REFUSED\t{file}\t{id}\t{e}"),
                    }
                    for (k, gap, same) in equalities(plain) {
                        println!("EQ\t{file}\t{id}\t{k}\t{gap:e}\t{}", if same { "same" } else { "two-numbers" });
                    }
                    for (pid, p) in &plain.points { println!("PT\t{file}\t{id}\t{pid}\t{:?}\t{:?}", p[0], p[1]); }
                    for (cid, c) in &plain.curves { if let Curve::Circle { radius, .. } = c { println!("CIRCLE\t{file}\t{id}\t{cid}\t{radius:?}"); } }
                }
                "solve" => {
                    let base = held.exact1_solve_on(None, 100);
                    for t in &tols {
                        match held.exact1_solve_on(*t, 100) {
                            Ok(s) => {
                                let moved = held.points.iter().zip(&s.points).map(|(a, b)| (a.1[0] - b.1[0]).abs().max((a.1[1] - b.1[1]).abs())).fold(0f64, f64::max);
                                let rmove = s.radii.iter().map(|(c, r)| radius(held, *c).map_or(0., |q| (q - r).abs())).fold(0f64, f64::max);
                                let worst = s.rows.iter().map(|r| r.off).fold(0f64, f64::max);
                                let stored_worst = held.exact1_rows().map(|rows| rows.iter().map(|r| r.off).fold(0f64, f64::max)).unwrap_or(f64::NAN);
                                let dof0 = base.as_ref().map_or(usize::MAX, |b| b.dof);
                                println!("SOLVE\t{file}\t{id}\t{}\t{}\t{}\t{:e}\t{:e}\t{:e}\t{:e}\t{:e}\t{:e}\t{}\t{}", t.map_or("adapter".into(), |t| format!("{t:e}")),
                                    s.converged, s.iterations, s.residual, s.tol_abs, moved, rmove, stored_worst, worst, s.dof, dof0);
                            }
                            Err(e) => println!("SOLVE-REFUSED\t{file}\t{id}\t{e}"),
                        }
                    }
                }
                "cpu" => {
                    for _ in 0..reps { let _ = held.exact1_solve_on(cpu_tol, 100); }
                }
                "tighten" => {
                    if let Ok(s) = held.exact1_solve_on(cpu_tol, 100) {
                        let worst = s.rows.iter().map(|r| r.off).fold(0f64, f64::max);
                        let stored = held.exact1_rows().map(|rows| rows.iter().map(|r| r.off).fold(0f64, f64::max)).unwrap_or(f64::NAN);
                        // put in place only a pose that is no worse than the stored one and still accepted
                        if worst <= stored.max(1e-6) && worst <= 1e-6 { changes.push((*id, s.points.clone(), s.radii.clone())); }
                        else { println!("TIGHTEN-KEPT\t{file}\t{id}\t{stored:e}\t{worst:e}"); }
                    }
                }
                _ => panic!("mode"),
            }
        }
        if mode == "tighten" {
            let before = doc.to_json();
            for (id, p, r) in &changes { doc.exact1_set_pose(*id, p, r); }
            let after = doc.to_json();
            println!("TIGHTEN\t{file}\t{}\t{}\t{}", text == before, before == after, changes.len());
            if let Some(dir) = &out_dir {
                let rel = file.trim_start_matches('/').replace('/', "__");
                std::fs::write(format!("{dir}/{rel}.before"), &before).unwrap();
                std::fs::write(format!("{dir}/{rel}.after"), &after).unwrap();
            }
        }
    }
    println!("SKETCHES\t{sketches}");
}
