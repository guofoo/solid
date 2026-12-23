//! Review DZ, second read: every row of shell_flush's two tables and twelve of my own,
//! written as one TSV row each (route, raw, shown reading, step, written). No assertion.
#[path = "shell_flush/cases.rs"]
mod cases;
#[path = "shell_flush/document.rs"]
mod document;

use cases::{Case, Shape};
use solid_engine::{shown_step, MeshEngine};
use std::io::Write;
use std::time::Duration;

fn cpu() -> f64 {
    let mut ru: [i64; 18] = [0; 18];
    extern "C" {
        fn getrusage(who: i32, usage: *mut i64) -> i32;
    }
    unsafe { getrusage(0, ru.as_mut_ptr()) };
    (ru[0] as f64 + (ru[1] & 0xffff_ffff) as f64 * 1e-6) + (ru[2] as f64 + (ru[3] & 0xffff_ffff) as f64 * 1e-6)
}

#[test]
fn review_dz_join_rows() {
    let Ok(out) = std::env::var("REVIEW_DZ_JOIN_OUT") else { return };
    let mut tsv = std::fs::File::create(&out).unwrap();
    writeln!(tsv, "table\tshape\tslope\twall\tinset\tlength\twidth\theight\tresult\texact\trawV\trawA\tshownV\terrV\tshownA\terrA\tstepV\tstepA\twrittenV\twrittenA\tcpu_s\tsentence").unwrap();
    let boss = cases::related()[0];
    let mut mine = vec![];
    for (slope, wall) in [(0.005, 0.05), (0.02, 0.05), (0.1, 0.05), (0.5, 0.05), (0.05, 0.5), (0.05, 2.), (0.01, 1.)] {
        mine.push(Case { shape: Shape::Single, slope, wall, ..boss });
    }
    for (slope, wall) in [(0.05, 0.05), (0.1, 0.05), (0.5, 0.05), (0.1, 1.), (0.25, 2.)] {
        mine.push(Case { shape: Shape::Draft, slope, wall, ..boss });
    }
    let tables = [("reduction", cases::reduction()), ("related", cases::related()), ("mine", mine)];
    for (table, rows) in tables {
        for c in rows.into_iter().take(100) {
            let recipe = document::recipe(c);
            let head = format!("{table}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}", c.shape, c.slope, c.wall, c.inset, c.length, c.width, c.height);
            let t0 = cpu();
            let r = MeshEngine::new().build_within(&recipe, Duration::from_secs(120));
            let dt = cpu() - t0;
            match r {
                Err(e) => writeln!(tsv, "{head}\trefused\t\t\t\t\t\t\t\t\t\t\t\t{dt:.4}\t{}", e.message.replace(['\t', '\n'], " ")).unwrap(),
                Ok(m) => {
                    let rd = [m.shown_volume(0.), m.shown_area(0.)];
                    let st = rd.map(|b| shown_step(b.error));
                    let wr = rd.map(|b| b.readable(None).map(|v| format!("{v:.3}")).unwrap_or("withheld".into()));
                    writeln!(
                        tsv,
                        "{head}\tbuilt\t{}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{}\t{}\t{}\t{dt:.4}\t",
                        if m.exact { "exact" } else { "tri" },
                        m.volume, m.area, rd[0].value, rd[0].error, rd[1].value, rd[1].error, st[0], st[1], wr[0], wr[1]
                    )
                    .unwrap();
                }
            }
        }
    }
}
