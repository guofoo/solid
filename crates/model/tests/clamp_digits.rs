//! By-hand session 8 on v0.34, the split clamp (`docs/notes/2026-12-03/by-hand-8/parts`): a
//! block, a bore through it cut from its front face, a slit from the bore to the top, a
//! counterbored cross hole, and a chamfer of 1 on both rims of the bore, each cut by the slit.
//! Each step against its closed form, by the window's digits; and its STEP file read back, by
//! our importer and by the independent reader, to the same part.
#[path = "support/temp_place.rs"]
mod temp_place;
use solid_engine::{import_step, shown_step, MeshEngine, Solid, StepFile};
use solid_model::Document;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}


fn parts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes/2026-12-03/by-hand-8/parts")
}

fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    let mut s = f(a) + f(b);
    for i in 1..n {
        s += if i % 2 == 1 { 4. } else { 2. } * f(a + i as f64 * h);
    }
    s * h / 3.
}

/// The clamp's volume after each of its four cuts, by formula: a block `width` x `height` x 30
/// with a bore of radius r whose axis is 14 above the bottom; a slit of 2 from the bore up; a
/// cross hole of 5.5 along the width, 6 below the top, counterbored 10 x 5.5 from the side and
/// through the slit; a chamfer of 1 on both rims (see `crates/engine/tests/slit_chamfers.rs`).
fn steps(width: f64, height: f64, r: f64) -> [f64; 4] {
    let (t, w, c) = (30., 2., 1.);
    let bore = width * height * t - PI * r * r * t;
    let a = w / 2.;
    let slit = bore - t * (w * (height - 14.) - (a * (r * r - a * a).sqrt() + r * r * (a / r).asin()));
    let hole = slit - PI * (2.75f64.powi(2) * (width - w - 5.5) + 25. * 5.5);
    let in_slit = simpson(|p| (r + c - p) * p * 2. * (w / (2. * p)).asin(), r, r + c, 20000);
    let chamfer = hole - 2. * (PI * c * c * (r + c / 3.) - in_slit);
    [bore, slit, hole, chamfer]
}

fn reader(step: &Path) -> f64 {
    let out = std::process::Command::new("python3")
        .args(["-B", concat!(env!("CARGO_MANIFEST_DIR"), "/../engine/tests/step_readback/check.py")])
        .arg(step)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = String::from_utf8_lossy(&out.stdout);
    out[out.find("\"volume\": ").unwrap() + 10..].split([',', '}']).next().unwrap().trim().parse().unwrap()
}

#[test]
fn the_clamp_reads_its_closed_forms_and_reads_back_from_its_own_step_file() {
    let dir = temp_place::TempPlace::new("clamp-digits");
    std::fs::create_dir_all(&dir).unwrap();
    // As built (bore 20, 50 x 36), and after the hard change (bore 24, 56 x 40).
    for (file, width, height, r) in [("clamp-built.solid", 50., 36., 10.), ("clamp.solid", 56., 40., 12.)] {
        let doc = Document::open(&parts().join(file)).unwrap();
        for ((id, what), truth) in [(5u64, "bore"), (10, "slit"), (11, "hole"), (12, "chamfer")].into_iter().zip(steps(width, height, r)) {
            let solid = doc.tagged_solid_of(id).unwrap();
            let mesh = MeshEngine::new().build_within(&solid, hang()).unwrap();
            assert!(mesh.exact, "{file} {what}");
            let volume = mesh.shown_volume(doc.sketch_miss(id));
            let written = volume.shown();
            eprintln!("{file} {what}: {:.6} for {truth:.6}, off {:.1e} of {:.1e}: written {written}", mesh.volume, mesh.volume - truth, volume.error);
            assert!((volume.value - truth).abs() <= volume.error, "{file} {what}: {} for {truth}, beyond {}", volume.value, volume.error);
            assert!((written - truth).abs() <= shown_step(volume.error), "{file} {what}: written {written} for {truth}");
            if what == "bore" {
                // 44,575.22204: three decimals, the third right (v0.34 wrote 44,575.223).
                assert_eq!(shown_step(volume.error), 1e-3, "{file}: {volume:?}");
            }
            if what != "chamfer" {
                continue;
            }
            // Its STEP file: our importer takes it back (v0.34's was refused, "a boundary edge
            // lies off its surface"), the independent reader finds the closed form, and the part
            // read back is written to digits that agree with the native ones.
            let mut step = StepFile::default();
            step.add(what, &solid, [0.; 3], [0.; 3]).unwrap();
            let text = String::from_utf8(step.finish().unwrap()).unwrap();
            let path = dir.join(format!("{file}.step"));
            std::fs::write(&path, &text).unwrap();
            let independent = reader(&path);
            assert!((independent - truth).abs() < 1e-6, "{file}: the reader finds {independent} for {truth}");
            let imported = import_step(&text).unwrap();
            assert_eq!(imported.bodies.len(), 1, "{file}: {:?}", imported.omitted);
            let back = MeshEngine::new().build_within(&Solid::Imported(imported.bodies[0].1.clone()), hang()).unwrap();
            let read = back.shown_volume(0.);
            eprintln!("{file} read back: {:.6} +- {:.1e}, written {}; native {written}; the reader {independent:.6}", read.value, read.error, read.shown());
            assert!((read.value - truth).abs() <= read.error, "{file}: read back {} for {truth}, beyond {}", read.value, read.error);
            assert!((read.shown() - written).abs() <= shown_step(read.error).max(shown_step(volume.error)), "{file}: {} and {written}", read.shown());
        }
    }
    // v0.34's own export of the chamfered clamp, built mirrored: still refused, and why.
    let old = std::fs::read_to_string(parts().join("clamp-built.step")).unwrap();
    let refused = import_step(&old).err().unwrap_or_default();
    assert!(refused.contains("a boundary edge lies off its surface"), "{refused}");
    std::fs::remove_dir_all(&dir).unwrap();
}
