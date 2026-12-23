//! Review DZ: the faces that are not planar (FaceInfo.normal None) on the finding's row.
#[path = "shell_flush/cases.rs"]
mod cases;
#[path = "shell_flush/document.rs"]
mod document;

use cases::{Case, Shape};
use solid_engine::MeshEngine;
use std::io::Write;
use std::time::Duration;

#[test]
fn review_dz_faces() {
    let Ok(out) = std::env::var("REVIEW_DZ_FACES_OUT") else { return };
    let mut f = std::fs::File::create(&out).unwrap();
    let boss = cases::related()[0];
    for (shape, slope, wall) in [(Shape::Single, 0.05, 0.5), (Shape::Draft, 0.25, 1.)] {
        let c = Case { shape, slope, wall, ..boss };
        let m = MeshEngine::new().build_within(&document::recipe(c), Duration::from_secs(120)).unwrap();
        writeln!(f, "{shape:?} {slope} {wall}: exact {} faces {} curved {}", m.exact, m.face_info.len(), m.face_info.iter().filter(|x| x.normal.is_none()).count()).unwrap();
        for (i, x) in m.face_info.iter().enumerate().take(200) {
            writeln!(f, "  face {i} area {:.4} middle {:?} normal {:?}", x.area, x.middle.map(|v| (v * 1000.).round() / 1000.), x.normal.map(|n| n.map(|v| (v * 1e6).round() / 1e6))).unwrap();
        }
    }
}
