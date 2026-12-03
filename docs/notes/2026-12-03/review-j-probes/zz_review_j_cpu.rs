//! Review J: CPU per typed dimension, warm document, on the channel sketch and on 500 curves.
use solid_engine::{Constraint, Outline, Plane};
use solid_model::*;
const CHANNEL: &str = include_str!("../../../docs/notes/2026-12-02/by-hand-5/channel.solid");
fn cpu() -> f64 {
    #[repr(C)] struct TimeVal { sec: i64, usec: i32 }
    #[repr(C)] struct RUsage { utime: TimeVal, stime: TimeVal, rest: [i64; 14] }
    extern "C" { fn getrusage(who: i32, usage: *mut RUsage) -> i32; }
    let mut u: RUsage = unsafe { std::mem::zeroed() };
    unsafe { getrusage(0, &mut u) };
    u.utime.sec as f64 + u.utime.usec as f64 * 1e-6 + u.stime.sec as f64 + u.stime.usec as f64 * 1e-6
}
#[test]
fn review_j_cpu() {
    let mut d = Document::from_json(CHANNEL).unwrap();
    let g = d.sketch_geometry(3).unwrap();
    let dims: Vec<_> = g.constraints.iter().filter_map(|&(id, c)| c.dimension_value().map(|v| (id, v))).collect();
    let _ = d.sketch_state(3);
    for round in 0..2 {
        for &(id, v) in &dims {
            let t = cpu();
            let r = d.sketch_set_dimension(3, id, v * if round == 0 { 1.05 } else { 1.0 });
            println!("CPU channel round {round} dim {id}: {:.4} s {:?}", cpu() - t, r.err());
        }
    }
    // 125 rectangles = 500 lines, each with a fixed corner and two lengths: fully fixed.
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    let mut lengths = vec![];
    for i in 0..125 {
        let x = (i % 25) as f64 * 20.;
        let y = (i / 25) as f64 * 20.;
        let o = d.sketch_add(s, Outline::Rect { center: [x + 5., y + 5.], size: [10., 10.] }).unwrap();
        let _ = o;
    }
    let g = d.sketch_geometry(s).unwrap();
    println!("CPU big sketch: {} points {} curves", g.points.len(), g.curves.len());
    let t = cpu();
    let mut many = vec![];
    for (k, &(_, c)) in g.curves.iter().enumerate() {
        if k % 4 == 0 {
            if let solid_engine::Curve::Line { a, .. } = c { many.push(Constraint::Fix(a)); }
        }
        if k % 4 < 2 { many.push(Constraint::Length(g.curves[k].0, 10.)); }
    }
    let added = d.sketch_constrain_many(s, &many);
    println!("CPU big constrain_many: {:.3} s ok {}", cpu() - t, added.is_ok());
    if let Ok(ids) = added { lengths = ids.into_iter().filter(|id| d.sketch_geometry(s).unwrap().constraints.iter().any(|(k, c)| k == id && matches!(c, Constraint::Length(..)))).collect(); }
    println!("CPU big state {:?}", d.sketch_state(s).map(|x| (x.state, x.freedom)));
    for (n, &id) in lengths.iter().take(3).enumerate() {
        let t = cpu();
        let r = d.sketch_set_dimension(s, id, 12. + n as f64);
        println!("CPU big edit {id}: {:.4} s {:?}", cpu() - t, r.err());
    }
    // The same sketch, not fully fixed: drop the fixes.
    let fixes: Vec<_> = d.sketch_geometry(s).unwrap().constraints.iter().filter(|(_, c)| matches!(c, Constraint::Fix(_))).map(|(k, _)| *k).collect();
    for k in fixes { d.sketch_unconstrain(s, k); }
    for (n, &id) in lengths.iter().skip(5).take(3).enumerate() {
        let t = cpu();
        let r = d.sketch_set_dimension(s, id, 12. + n as f64);
        println!("CPU big under edit {id}: {:.4} s {:?} state {:?}", cpu() - t, r.err(), d.sketch_state(s).map(|x| (x.state, x.freedom)));
    }
}
