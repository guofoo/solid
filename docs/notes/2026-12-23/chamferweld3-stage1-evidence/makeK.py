from pathlib import Path
p=Path('vendor/csg_brep/src/mass/integrator/properties.rs')
s=p.read_text()
s=s.replace('fn selected_properties(','''// A face trim welded across a narrow gap can leave nonzero projected
// area on a topologically closed shell. A common integration origin
// then turns separation into a spurious first moment. For the volume
// and centroid queries integrate each material shell locally. Inner
// shells retain their signed volume. Leave single-shell sums alone.
#[derive(Default)]
struct ShellIntegral {
    bounds: Extent3d,
    sum: PreciseProperties,
}

fn shell_integrals(
    k: &Kernel,
    b: &Brep,
    list: &[FaceId],
) -> Result<std::collections::BTreeMap<crate::topology::ShellId, ShellIntegral>> {
    let mut parts = std::collections::BTreeMap::<_, ShellIntegral>::new();
    let mut uses = Vec::new();
    for &f in list {
        let up = b.face(f)?.faceuse.ok_or_else(|| SolidError::null_pointer(OP))?;
        let mate = b.faceuse(up)?.mate.ok_or_else(|| SolidError::null_pointer(OP))?;
        if faceuse_region(b, up)? == faceuse_region(b, mate)? {
            continue;
        }
        for fu in [up, mate] {
            if !region_void(b, faceuse_region(b, fu)?)? {
                let id = b.faceuse(fu)?.shell.ok_or_else(|| SolidError::null_pointer(OP))?;
                parts.entry(id).or_default();
                uses.push((id, f));
            }
        }
    }
    if parts.len() < 2 {
        parts.clear();
    } else {
        for (id, f) in uses {
            let part = parts.get_mut(&id).ok_or_else(|| SolidError::sm_err(OP))?;
            part.bounds = part.bounds.union(&face_box(k, b, f)?);
        }
    }
    Ok(parts)
}

fn selected_properties(''')
s=s.replace('    for f in faces(b)? {\n        let mut mass', '''    let list = faces(b)?;
    let mut parts = if flags != PPF_ALL {
        shell_integrals(k, b, &list)?
    } else {
        Default::default()
    };
    for f in list {
        let mut mass''')
s=s.replace('                let delta = face_properties(','\.').replace('\\.', '''                let part = if !parts.is_empty() && do_volume && separating {
                    let id = b.faceuse(fu)?.shell.ok_or_else(|| SolidError::null_pointer(OP))?;
                    parts.get_mut(&id)
                } else {
                    None
                };
                let (local, scale) = match &part {
                    Some(p) => (p.bounds.mid(), p.bounds.max_length().powi(2) / 100.),
                    None => (origin, estimated),
                };
                let delta = face_properties(''')
s=s.replace('                    origin,\n                    estimated,','                    local,\n                    scale,')
s=s.replace('                if separating && k.fixes.brep_area_between_solid_and_void {','''                if let Some(piece) = part {
                    add_selected(&mut piece.sum, &delta, mass.x, true, false);
                } else if separating && k.fixes.brep_area_between_solid_and_void {''')
s=s.replace('    for e in edges(b)? {\n        if !edge::is_wire', '''    for piece in parts.values() {
        total.volume += piece.sum.volume;
        total.mass += piece.sum.mass;
        total.moments[4] += piece.sum.moments[4] + (piece.bounds.mid() - origin) * piece.sum.mass;
    }
    for e in edges(b)? {
        if !edge::is_wire''')
Path('/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferweld3/properties.rs').write_text(s)
