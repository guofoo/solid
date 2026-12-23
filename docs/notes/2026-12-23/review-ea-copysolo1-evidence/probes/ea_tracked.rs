//! Review EA, items 9 and 10: tracked parts on a tree, every root: route, volume, area, centre
//! (bits), sentence, and the CPU time of the build (process CPU clock of the thread).
//! Args: <list> <repo-root> <shard> <shards>    (one process per shard; one thread each)
use solid_engine::{MeshEngine, LAST_ALLOWANCE};
use solid_model::Document;

fn cpu() -> f64 {
    let mut ts = libc_timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { clock_gettime(12 /* CLOCK_THREAD_CPUTIME_ID on macOS */, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}
#[repr(C)]
struct libc_timespec { tv_sec: i64, tv_nsec: i64 }
extern "C" { fn clock_gettime(clk: u32, tp: *mut libc_timespec) -> i32; }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let files = std::fs::read_to_string(&a[1]).unwrap();
    let root = std::path::PathBuf::from(&a[2]);
    let shard: usize = a[3].parse().unwrap();
    let shards: usize = a[4].parse().unwrap();
    for (i, rel) in files.lines().filter(|l| !l.is_empty()).enumerate() {
        if i % shards != shard { continue; }
        let doc = match Document::open(&root.join(rel)) {
            Ok(d) => d,
            Err(e) => { println!("{rel}\t-\tOPEN_ERR\t{}", e.replace(['\n', '\t'], " ")); continue; }
        };
        for item in doc.roots().into_iter().filter(|it| it.is_body()) {
            let Some(s) = doc.tagged_solid_of(item.id) else { println!("{rel}\t{}\tNO_SOLID", item.id); continue };
            let t0 = cpu();
            let r = MeshEngine::new().build_within(&s, LAST_ALLOWANCE);
            let dt = cpu() - t0;
            match r {
                Ok(m) => println!("{rel}\t{}\t{}\tv={:016x}\ta={:016x}\tc={:016x},{:016x},{:016x}\t{}\tcpu={dt:.4}",
                    item.id, if m.exact { "exact" } else { "approx" }, m.volume.to_bits(), m.area.to_bits(),
                    m.centre[0].to_bits(), m.centre[1].to_bits(), m.centre[2].to_bits(),
                    m.approximation_reason().unwrap_or("").replace(['\n', '\t'], " ")),
                Err(e) => println!("{rel}\t{}\tFAIL\t{}\tcpu={dt:.4}", item.id, e.message.replace(['\n', '\t'], " ")),
            }
        }
    }
}
