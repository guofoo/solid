// Review J throw-away probe: the solver's differential test. Copied into crates/model/tests of the
// new and the old (v0.33.5) build. For every fully fixed sketch in the listed files, each driving
// dimension is set to +10 % and -10 %; the solved points (or the refusal) are written out.
use solid_model::*;
use std::io::Write;

#[test]
fn review_j_differential() {
    let list = std::env::var("REVIEWJ_LIST").expect("REVIEWJ_LIST");
    let out = std::env::var("REVIEWJ_OUT").expect("REVIEWJ_OUT");
    let mut w = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    for path in std::fs::read_to_string(list).unwrap().lines() {
        let text = std::fs::read_to_string(path).unwrap();
        let doc = match Document::from_json(&text) {
            Ok(d) => d,
            Err(e) => { writeln!(w, "FILE {path} REFUSED {}", e.replace('\n', " ")).unwrap(); continue; }
        };
        let sketches: Vec<_> = doc.items().iter().filter(|i| matches!(i.kind, Kind::Sketch(_))).map(|i| i.id).collect();
        for s in sketches {
            let Some(state) = doc.sketch_state(s) else { writeln!(w, "S {path} {s} NOSTATE").unwrap(); continue };
            let full = format!("{:?}", state.state) == "Full";
            let g = doc.sketch_geometry(s).unwrap();
            writeln!(w, "S {path} {s} state={:?} freedom={} points={} constraints={}", state.state, state.freedom, g.points.len(), g.constraints.len()).unwrap();
            {
                let mut pts = g.points.clone();
                pts.sort_by_key(|p| p.0);
                let txt: Vec<String> = pts.iter().map(|(id, p)| format!("{id}:{:.12}:{:.12}", p[0], p[1])).collect();
                let cur: Vec<String> = g.curves.iter().map(|c| format!("{:?}", c)).collect();
                writeln!(w, "B {path} {s} {}", txt.join(" ")).unwrap();
                writeln!(w, "C {path} {s} {}", cur.join(" | ")).unwrap();
                let cons: Vec<String> = g.constraints.iter().map(|c| format!("{:?}", c)).collect();
                writeln!(w, "K {path} {s} {}", cons.join(" | ")).unwrap();
            }
            for &(cid, c) in &g.constraints {
                let Some(v) = c.dimension_value() else { continue };
                for sign in std::env::var("REVIEWJ_FACTORS").map(|s| s.split(",").map(|x| x.parse::<f64>().unwrap()).collect::<Vec<_>>()).unwrap_or(vec![1.1_f64, 0.9]) {
                    let mut d = Document::from_json(&text).unwrap();
                    let t0 = cpu();
                    let r = d.sketch_set_dimension(s, cid, v * sign);
                    let dt = cpu() - t0;
                    let tag = if full { "FULL" } else { "UNDER" };
                    match r {
                        Ok(()) => {
                            let mut pts = d.sketch_geometry(s).unwrap().points;
                            pts.sort_by_key(|p| p.0);
                            let txt: Vec<String> = pts.iter().map(|(id, p)| format!("{id}:{:.12}:{:.12}", p[0], p[1])).collect();
                            let st = d.sketch_state(s).map(|x| format!("{:?}/{}", x.state, x.freedom)).unwrap_or_default();
                            let miss = d.sketch_geometry(s).unwrap().miss();
                            let st = format!("{st} miss={miss:.3e}");
                            writeln!(w, "E {tag} {path} {s} {cid} {sign} {:?} OK {st} cpu={dt:.6} {}", c, txt.join(" ")).unwrap();
                        }
                        Err(e) => writeln!(w, "E {tag} {path} {s} {cid} {sign} {:?} ERR cpu={dt:.6} {}", c, e.replace('\n', " ")).unwrap(),
                    }
                }
            }
        }
    }
}

fn cpu() -> f64 {
    // Thread CPU time via getrusage(RUSAGE_THREAD is not on macOS): use process user+sys time.
    #[repr(C)]
    struct TimeVal { sec: i64, usec: i32 }
    #[repr(C)]
    struct RUsage { utime: TimeVal, stime: TimeVal, rest: [i64; 14] }
    extern "C" { fn getrusage(who: i32, usage: *mut RUsage) -> i32; }
    let mut u: RUsage = unsafe { std::mem::zeroed() };
    unsafe { getrusage(0, &mut u) };
    u.utime.sec as f64 + u.utime.usec as f64 * 1e-6 + u.stime.sec as f64 + u.stime.usec as f64 * 1e-6
}
