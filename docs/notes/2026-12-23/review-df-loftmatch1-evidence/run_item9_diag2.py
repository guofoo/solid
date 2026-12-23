import os, subprocess, time
from pathlib import Path

ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewP")
DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df")
SHELL_RS = ROOT / "crates/engine/src/shell.rs"
ORIG = SHELL_RS.read_text()
ENV = dict(os.environ, CARGO_BUILD_JOBS="4", RUST_TEST_THREADS="4")

PROBE = r'''
use solid_engine::{rounded_within, shown_step, FacePick, MeshEngine, Outline, Plane, Segment, P2};
use solid_model::Document;
use std::time::Duration;

fn l_pts(d: [f64; 4], k: f64) -> Vec<P2> {
    let [w, h, nw, nh] = d.map(|x| x * k);
    vec![
        [-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2. - nh],
        [w / 2. - nw, h / 2. - nh], [w / 2. - nw, h / 2.], [-w / 2., h / 2.],
    ]
}
fn path(pts: &[P2]) -> Outline {
    Outline::Path {
        start: pts[0],
        segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
    }
}

#[test]
fn df_item9_bent_l3() {
    let mut engine = MeshEngine::new();
    // Middle section bends inward/outward so EVERY side has a real bend at z=12.5*k -> degree-4 vertices -> cutter ALWAYS declines!
    let specs = [
        [40., 30., 15., 12.],
        [36., 28., 14., 11.],
        [28., 22., 10., 8.],
    ];
    for lean in [0., 10.] {
        for k in [1., 10., 100., 1e3, 1e4, 1e5] {
            for t in [0.05, 0.5] {
                let mut doc = Document::new();
                let mut ids = Vec::new();
                for (i, d) in specs.iter().enumerate() {
                    let frac = i as f64 / 2.;
                    let Some(id) = doc.add_sketch_placed(Plane::Xy, [k * lean * frac, 0., k * 25. * frac], [0.; 3]) else { continue };
                    if doc.try_sketch_add(id, path(&l_pts(*d, k))).is_err() { continue; }
                    ids.push(id);
                }
                if ids.len() != 3 { continue; }
                let Ok(loft) = doc.loft(&ids) else { continue };
                let pt = [k * (lean - 28. / 4.), -k * 22. / 4., k * 25.];
                let Some(sh) = doc.shell(loft, t, Some(FacePick { point: pt, normal: [0., 0., 1.] })) else { continue };
                let label = format!("L3BENT_lean{lean}_k{k}_t{t}");
                eprintln!("DF9B_CASE {label}");
                match engine.build_within(&doc.tagged_solid_of(sh).unwrap(), Duration::from_secs(120)) {
                    Ok(m) => {
                        let sv = m.shown_volume(0.);
                        eprintln!("DF9B_RES {label} OK vol={:.3} vw={:.3} step={}", m.volume, rounded_within(sv.value, sv.error), shown_step(sv.error));
                    }
                    Err(e) => eprintln!("DF9B_RES {label} ERR {}", e.message),
                }
            }
        }
    }
}
'''

EDITS = [
    (
        """    if (on - whole).abs() > 1e-7 * whole { return Ok(false); }""",
        """    if (on - whole).abs() > 1e-7 * whole { eprintln!("DF9B_WH FAIL_AREA on={:.6} whole={:.6} rel={:.3e}", on, whole, (on - whole).abs() / whole); return Ok(false); }""",
    ),
    (
        """            if d < t / 2. && stock.triangle_normal(k as usize).dot(n) < -(1. - 1e-6) { return Ok(false); }""",
        """            if d < t / 2. && stock.triangle_normal(k as usize).dot(n) < -(1. - 1e-6) { eprintln!("DF9B_WH FAIL_SHEET d={:.3e} t={:.3e}", d, t); return Ok(false); }""",
    ),
    (
        """                    if !strip && dst.inside(p) { return Ok(false); }""",
        """                    if !strip && dst.inside(p) { eprintln!("DF9B_WH FAIL_INTERIOR depth={}", depth); return Ok(false); }""",
    ),
    (
        """    Ok(true)
}

// A rectangular prism""",
        """    eprintln!("DF9B_WH PASS");
    Ok(true)
}

// A rectangular prism""",
    ),
]

def restore():
    subprocess.run(["git", "checkout", "--", "crates/engine/src/shell.rs"], cwd=ROOT, check=True)
    p = ROOT / "crates/model/tests/df_probe_9b.rs"
    if p.exists():
        p.unlink()

try:
    src = ORIG
    for old, new in EDITS:
        assert old in src
        src = src.replace(old, new, 1)
    SHELL_RS.write_text(src)
    (ROOT / "crates/model/tests/df_probe_9b.rs").write_text(PROBE)
    ts = subprocess.run(["date"], text=True, capture_output=True).stdout.strip()
    t0 = time.monotonic()
    r = subprocess.run(
        ["cargo", "test", "--release", "--offline", "-p", "solid-model", "--test", "df_probe_9b", "--", "df_item9_bent_l3", "--exact", "--nocapture"],
        cwd=ROOT, env=ENV, text=True, capture_output=True
    )
    dt = time.monotonic() - t0
    (DIR / "item9_diag2.log").write_text(r.stdout + "\n--- STDERR ---\n" + r.stderr)
    print(f"=== item9_diag2 | start={ts} | exit={r.returncode} | wall={dt:.2f}s ===")
    for ln in (r.stdout + "\n" + r.stderr).splitlines():
        if ln.startswith(("DF9B_", "test result:")):
            print(ln)
finally:
    restore()
