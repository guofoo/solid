
// These tests check the scope of the switch. Compare against the same
// operation with the switch off, so a separate repair to either operation
// can change the topology on both sides.
fn vertex_count(enabled: bool, build: impl FnOnce(&mut Kernel, &mut Brep) -> Brep) -> usize {
    let mut k = Kernel::default();
    k.fixes = UpstreamFixes::all();
    k.fixes.offset_close_inset_loop_gaps = enabled;
    let mut part = stock(&mut k);
    let result = build(&mut k, &mut part);
    p1::vertices(&result, None).unwrap().len()
}

#[test]
fn inset_fix_leaves_outward_offset_alone() {
    let outward = |k: &mut Kernel, part: &mut Brep| {
        super::p2::offset_brep_simple(k, part, OffsetOptions {
            distance: 1.,
            extend_convex_edges: true,
            merge_results: true,
        }).unwrap()
    };
    assert_eq!(vertex_count(true, outward), vertex_count(false, outward));
}

#[test]
fn inset_fix_leaves_local_operation_alone() {
    use super::attributes;
    use super::p1::{OffsetExecutive, OffsetOperation};
    use super::p2::OffsetNotifications;
    use crate::error::EntityRef;
    use crate::geom::axis2_placement::Axis2Placement;
    use crate::topology::BrepId;

    // The usual local_operation wrapper leaves inset false and all() already
    // closes local gaps. Isolate the operation check on the executive itself.
    let local = |k: &mut Kernel, part: &mut Brep| {
        k.fixes.local_operation_step_walls = false;
        let faces = p1::faces(part, None).unwrap();
        let mut surfaces = Vec::new();
        let mut moved = 0;
        for &f in &faces {
            let mut surface = face::p2::surface(part, f).unwrap().unwrap().copy_and_add_analytics(k).unwrap();
            if corners(part, f).iter().all(|p| (p.z - 40.).abs() < 1e-8) {
                let shift = Axis2Placement::new(Vec3::Z * -0.05, Vec3::X, Vec3::Y);
                surface.transform(k, &shift, None).unwrap();
                moved += 1;
            }
            surfaces.push(surface);
        }
        assert_eq!(moved, 1);
        let mut exec = OffsetExecutive::new(OffsetOperation::LocalOperation, 50., part.tolerance()/2.);
        exec.set_local_surfaces(&faces, surfaces);
        exec.set_extend_convex_edges(true);
        exec.set_inset(true);

        let id = EntityRef::Brep(BrepId::from_index(0));
        part.set_key(attributes::original_key(id).key);
        let mut notes = OffsetNotifications {
            records: &mut attributes::simple_records(part),
            attributes: &mut AttributeStore::default(),
            original_key_of: &attributes::original_key,
            result_key_of: &attributes::result_key,
            original_curve_ref: &attributes::original_curve,
            result_curve_ref: &attributes::result_curve,
            boolean_source_lists: &attributes::source_lists,
            result_brep: attributes::result_key(id),
            merge_identities: Some(&attributes::SimpleIdentities),
        };
        exec.do_extended_offset(k, Some(part), &mut notes).unwrap()
    };
    assert_eq!(vertex_count(true, local), vertex_count(false, local));
}
