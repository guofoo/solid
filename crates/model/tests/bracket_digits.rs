//! By-hand session 8's bracket (`docs/notes/2026-12-03/by-hand-8/parts/bracket.solid`): three
//! numbers for one part (the kernel 96,115.9209, the designer's hand 96,115.9203, the reader of
//! its STEP file 96,115.9163). The closed form, step by step, is 96,115.920554; the kernel and
//! the independent reader both give it now, at every step. Both had gone wrong the same way: the
//! L is drawn on the Right plane, which was built by a scale of (-1, 1, -1), and the kernel
//! measured faces so built 3.7e-4 off and wrote them to STEP 4.5e-3 off.
#[path = "support/temp_place.rs"]
mod temp_place;
use solid_engine::{MeshEngine, StepFile};
use solid_model::Document;
use std::f64::consts::PI;
use std::path::Path;
use std::time::Duration;

fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

#[test]
fn the_brackets_volume_is_its_closed_form_by_the_kernel_and_by_its_step_file() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes/2026-12-03/by-hand-8/parts/bracket.solid");
    let doc = Document::open(&file).unwrap();
    // Saved by v0.34 with its L on the Right plane: it opens unchanged and saves the same bytes.
    assert!(!doc.is_modified());
    assert_eq!(doc.to_json(), std::fs::read_to_string(&file).unwrap());
    // An L of 50 x 10 and 8 x 55, 100 long: 94,000. Two gussets, a right triangle of legs 30
    // less the 2 x (30 + 28) / 2 of it inside the foot, 6 thick: 2 x 392 x 6. A chamfer of 1
    // along the foot's outer edge: 50. Four holes of 6.6 through the foot's 10. A slot 11 long
    // with round ends of 4.5 through the upright's 8. A fillet of 3 in the inner corner between
    // the gussets, 68 long: 9 (1 - pi/4) x 68.
    let steps = [
        (7u64, 94000. + 2. * 392. * 6.),
        (14, 94000. + 4704. - 50.),
        (9, 98654. - 4. * PI * 3.3 * 3.3 * 10.),
        (12, 98654. - 4. * PI * 3.3 * 3.3 * 10. - (99. + PI * 4.5 * 4.5) * 8.),
        (13, 98654. - 4. * PI * 3.3 * 3.3 * 10. - (99. + PI * 4.5 * 4.5) * 8. + 9. * (1. - PI / 4.) * 68.),
    ];
    let dir = temp_place::TempPlace::new("bracket-digits");
    std::fs::create_dir_all(&dir).unwrap();
    for (id, truth) in steps {
        let solid = doc.tagged_solid_of(id).unwrap();
        let mesh = MeshEngine::new().build_within(&solid, hang()).unwrap();
        assert!(mesh.exact);
        let volume = mesh.shown_volume(doc.sketch_miss(id));
        let mut step = StepFile::default();
        step.add("bracket", &solid, [0.; 3], [0.; 3]).unwrap();
        let path = dir.join(format!("{id}.step"));
        std::fs::write(&path, step.finish().unwrap()).unwrap();
        let out = std::process::Command::new("python3").args(["-B", concat!(env!("CARGO_MANIFEST_DIR"), "/../engine/tests/step_readback/check.py")]).arg(&path).output().unwrap();
        let out = String::from_utf8_lossy(&out.stdout);
        let reader: f64 = out[out.find("\"volume\": ").unwrap() + 10..].split([',', '}']).next().unwrap().trim().parse().unwrap();
        eprintln!("{}: {:.6} (+- {:.1e}), the reader {reader:.6}, the closed form {truth:.6}", doc.item(id).unwrap().name, mesh.volume, volume.error);
        assert!((volume.value - truth).abs() <= volume.error, "{id}: {} for {truth}", volume.value);
        assert!((reader - truth).abs() < 1e-6, "{id}: the reader {reader} for {truth}");
    }
    // The window writes 96115.921: the closed form 96,115.920554 to its last digit.
    let mesh = MeshEngine::new().build_within(&doc.tagged_solid_of(13).unwrap(), hang()).unwrap();
    assert_eq!(format!("{:.3}", mesh.shown_volume(0.).shown()), "96115.921");
    std::fs::remove_dir_all(&dir).unwrap();
}
