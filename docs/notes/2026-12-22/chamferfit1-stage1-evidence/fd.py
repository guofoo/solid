from pathlib import Path
import sys
D=sys.argv[1]=='D'
root=Path('vendor/csg_brep_model/src')
def change(file,*pairs):
 p=root/file
 s=p.read_text()
 for a,b in pairs:
  assert a in s,a
  s=s.replace(a,b)
 p.write_text(s)
change('query.rs',('''pub fn face_width_beside(k: &Kernel, b: &Body, edges: &[EdgeId]) -> Result<Option<f64>, BrepError> {''','''pub fn face_width_beside(k: &Kernel, b: &Body, edges: &[EdgeId]) -> Result<Option<f64>, BrepError> {
    width_on(k, b, edges, None)
}

/// Restrict the same search to the side lost during a bevel.
pub(crate) fn width_on(k: &Kernel, b: &Body, edges: &[EdgeId], side: Option<(EdgeId, FaceId)>) -> Result<Option<f64>, BrepError> {'''),('''        for face in edge::faces(b, p, None)? {''','''        for face in edge::faces(b, p, None)? {
            if side.is_some_and(|pair| pair != (p, face)) { continue; }'''))
change('tess.rs',('''    gap_stop_tol: f64,
) -> Result<Vec<TargetRailStats>, BrepError>''','''    gap_stop_tol: f64,
    consumed: &mut Vec<(usize, FaceId)>,
) -> Result<Vec<TargetRailStats>, BrepError>'''),('''    Ok(results)
}

/// A face's surface kind''','''    for (i, t) in snap.targets.iter().enumerate() {
        for (index, id) in [(t.f1_idx, t.f1_id), (t.f2_idx, t.f2_id)] {
            if !surviving_old.contains(&index) { consumed.push((i, id)); }
        }
    }
    Ok(results)
}

/// A face's surface kind'''))
sig='pub fn chamfer_measured(k: &mut Kernel, b: &mut Body, edges: &[EdgeId], size: f64) -> Result<usize, BrepError> {'
change('ops.rs',(sig,sig+'''
    chamfer_trial(k, b, edges, size).map(|pair| pair.0)
}

pub(crate) fn chamfer_trial(k: &mut Kernel, b: &mut Body, edges: &[EdgeId], size: f64) -> Result<(usize, f64), BrepError> {'''),('let (radii, snap) = {','let (radii, snap, pre) = {'),('        (radii, snap)\n','        (radii, snap, pre)\n'),('verify_chamfer_rails(k, &mut b.clone(), &snap, size)','verify_chamfer_rails(k, &mut b.clone(), &snap, size, &pre, edges)'),('''    size: f64,
) -> Result<usize, BrepError> {
    let stats = crate::tess::measure_chamfer_rails(k, b, snap, size, CHAMFER_RAIL_TOL)?;''','''    size: f64,
    pre: &Body,
    edges: &[EdgeId],
) -> Result<(usize, f64), BrepError> {
    let mut consumed = Vec::new();
    let stats = crate::tess::measure_chamfer_rails(k, b, snap, size, CHAMFER_RAIL_TOL, &mut consumed)?;'''),('    evaluate_chamfer_rail_stats(&stats, size)','''    let count = evaluate_chamfer_rail_stats(&stats, size)?;
    let mut displacement = 0.0_f64;
    for (i, face) in consumed {
        if let Some(w) = crate::query::width_on(k, pre, edges, Some((edges[i], face)))? {
            let delta = (size - w).abs();
            if delta > 32.0 * f64::EPSILON * size.max(w) {
                displacement += delta;
            }
        }
    }
    if displacement == 0.0 { return Ok((count, 0.0)); }
    // Trial envelope for an extruded strip. Charge the whole pre-blend skin
    // swept by the discrepancy, including a curved neighbour.
    let (volume, area) = crate::query::volume_area(k, &mut pre.clone(), 1e-9)?;
    let swept = area * displacement;
    if std::env::var_os("FIT_TRACE").is_some() {
        eprintln!("WELD {size} {displacement} {area} {volume} {swept}");
    }
'''+('''    Ok((count, swept))''' if D else '''    // The straight stock has only summation rounding on its exact volume.
    let after = crate::query::volume(k, b, 1e-9)?;
    if swept > 1e-14 * after.abs() {
        return Err(BrepError::Kernel(CHAMFER_RAIL_SIZE_REFUSAL.into()));
    }
    Ok((count, 0.0))''')))
if D:
 change('engine.rs',('pub chamfer_unmeasured: usize,','pub chamfer_unmeasured: usize,\n    pub weld_volume: f64,'),('\n    chamfer_unmeasured: usize,','\n    chamfer_unmeasured: usize,\n    weld_volume: f64,'),('chamfer_unmeasured: 0','chamfer_unmeasured: 0, weld_volume: 0.0'),('self.chamfer_unmeasured = 0;','self.chamfer_unmeasured = 0;\n            self.weld_volume = 0.0;'),('inherited_unmeasured += prev.chamfer_unmeasured;','inherited_unmeasured += prev.chamfer_unmeasured;\n                        self.weld_volume += prev.weld_volume;'),('names: None, chamfer_unmeasured }','names: None, chamfer_unmeasured, weld_volume: self.weld_volume }'),('chamfer_unmeasured: kept.chamfer_unmeasured,','chamfer_unmeasured: kept.chamfer_unmeasured,\n                    weld_volume: kept.weld_volume,'),('self.chamfer_unmeasured = ops::chamfer_measured','(self.chamfer_unmeasured, self.weld_volume) = ops::chamfer_trial'))
 change('ops/shell_round.rs',('chamfer_unmeasured: 0,','chamfer_unmeasured: 0,\n        weld_volume: 0.0,'))
 change('../../../crates/engine/src/exact.rs',('        for face in properties.faces {','        mesh.fitted.volume += properties.weld_volume;\n        for face in properties.faces {'))
