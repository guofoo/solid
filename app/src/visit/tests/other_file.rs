use super::*;

/// The other document: two boxes, a sphere and a cylinder, with ids 1 to 4, the ids the first
/// document's rows have too.
pub(super) fn other_file(folder: &crate::tests::temp_place::TempPlace) -> std::path::PathBuf {
    let mut d = Document::new();
    for kind in [ShapeKind::Box, ShapeKind::Sphere, ShapeKind::Cylinder, ShapeKind::Box] {
        let id = d.add(kind);
        d.set_position(id, [id as f64 * 50., 0., 0.]);
    }
    let path = folder.join("other.solid");
    d.save(&path).unwrap();
    path
}
