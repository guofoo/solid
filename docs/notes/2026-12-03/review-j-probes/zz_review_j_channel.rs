//! Review J: the channel sketch, each dimension +5 % and then back to its value.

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
fn review_j_channel_back() {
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
}
