from pathlib import Path
d=Path('vendor/csg_brep_model/src')
p=d/'tess.rs'
s=p.read_text().replace('fn drop_point_on_curve(', 'pub(crate) fn drop_point_on_curve(')
i=s.index('pub(crate) fn measure_chamfer_rails(')
i=s.rfind('\n\n',0,i)+2
s=s[:i]+'''/// Incidences already classified while verifying the rails. A side may
/// survive in several pieces, or disappear, when two trims are welded.
pub(crate) struct ChamferBoundary {
    pub surviving: HashSet<usize>,
    pub corners: HashSet<VertexId>,
    pub matches: HashMap<FaceId, Vec<usize>>,
}

'''+s[i:]
s=s.replace('Vec<TargetRailStats>, HashSet<usize>, HashSet<VertexId>', 'Vec<TargetRailStats>, ChamferBoundary')
s=s.replace('let corners = face_vertices.into_iter().filter(|(f, _)| is_new(*f))\n        .flat_map(|(_, vertices)| vertices).collect();\n    Ok((results, surviving_old, corners))', '''let corners = face_vertices.into_iter().filter(|(f, _)| is_new(*f))
        .flat_map(|(_, vertices)| vertices).collect();
    Ok((results, ChamferBoundary { surviving: surviving_old, corners, matches: matched_old }))''')
p.write_text(s)
p=d/'ops.rs'
p.write_text(p.read_text().replace('stats, surviving, corners','stats, boundary').replace('&surviving, &corners','&boundary'))
p=d/'ops/weld.rs'
s=p.read_text().replace('use crate::tess::ChamferSnapshot;', 'use crate::tess::{ChamferSnapshot, ChamferBoundary};')
s=s.replace('surviving: &HashSet<usize>,\n    corners: &HashSet<VertexId>,','boundary: &ChamferBoundary,').replace('if surviving.contains','if boundary.surviving.contains')
s=s.replace('corners: &HashSet<VertexId>) -> Result<f64, BrepError> {\n    let mut distance = 0_f64;', 'corners: &HashSet<VertexId>, mut distance: f64) -> Result<f64, BrepError> {')
s=s.replace('if shift > rounding {\n                distance = distance.max(shift + rounding);','if shift > distance + rounding {\n                distance = shift + rounding;')
s=s.replace('let shift = separation(k, result, corners)?;\n    distance = distance.max(shift);','distance = separation(k, result, &boundary.corners, distance)?;')
s=s.replace('    let mut rail_zone', '    let mut rail_zone')
s=s.replace('        for &new in &vertices {\n            gap = gap.min(p.distance(result.vertex(new)?.point));\n        }','''        let mut on_bevel = false;
        for &new in &vertices {
            let d = p.distance(result.vertex(new)?.point);
            if d < gap {
                gap = d;
                on_bevel = boundary.corners.contains(&new);
            }
        }''')
s=s.replace('if gap > rounding && gap <= rail_zone + old.tolerance + rounding {','''if gap <= rounding { continue; }
        // The zone limits the miss across a rail, never the slide along
        // its neighbour. For a longer slide require an old side corner
        // at the requested setback AND a replacement on the bevel.
        let zone = rail_zone + old.tolerance + rounding;
        if gap <= zone || (on_bevel && snap.targets.iter().any(|t| {
            let projection = crate::tess::drop_point_on_curve(k, &t.curve, &t.interval, p, None, size);
            let Ok(Some((_,_,d))) = projection else {return false};
            (d - size).abs() <= zone && [t.f1_id, t.f2_id].iter().any(|&side| {
                makepad_csg_brep::topology::face::p4::vertices(stock,side,None,false,None)
                    .is_ok_and(|vs| vs.contains(&id))
            })
        })) {''')
s=s.replace('result, edges, snap, size, stock_area);','result, snap, boundary, size, stock_area);')
p.write_text(s)
p=d/'ops/weld/planar.rs'
s=p.read_text().replace('Body, EdgeId, Kernel','Body, ChamferBoundary, Kernel').replace('properties::brep_area','properties::face_area').replace('area_lost: f64','bevel_area: f64').replace('bevel: Vec3) {','bevel: Vec3) -> Option<f64> {').replace('if clipped.len()<3{return;}','if clipped.len()<3{return Some(0.);}')
s=s.replace('self.area_lost+=area.abs()*(1.-normal.dot(bevel));','self.bevel_area+=area.abs()*normal.dot(bevel);\n        Some(area.abs())')
s=s.replace('edges:&[EdgeId],snap:&ChamferSnapshot,','snap:&ChamferSnapshot,boundary:&ChamferBoundary,').replace('if edges.len()!=1 || !matches!', 'if !matches!')
s=s.replace('    for (f,old) in faces.into_iter().zip(&snap.faces) {','''    let mut residual=Vec::new();
    for (f,old) in faces.into_iter().zip(&snap.faces) {''')
s=s.replace('cut.face(&points,normal,bevel);','''let removed = cut.face(&points,normal,bevel)?;
        residual.push(face_area(k,stock,f,1e-9).ok()? - removed);''')
s=s.replace('let area=brep_area(k,&mut copy,1e-9).ok()?;', '''// Charge absolute changes before summing so a loss on one
    // face cannot hide a gain on another (Properties of one face).
    for f in p1::faces(result,None).ok()? {
        let a=face_area(k,&mut copy,f,1e-9).ok()?;
        match boundary.matches.get(&f)?.as_slice() {
            []=>cut.bevel_area-=a,
            &[i]=>residual[i]-=a,
            _=>return None,
        }
    }''')
s=s.replace('    let mut dv=(wanted-v).abs();','''    let mut dv=(wanted-v).abs();
    let vertices=p1::vertices(result,None).ok()?;
    let anchor=result.vertex(*vertices.first()?).ok()?.point;
    let mut span=0_f64;
    for id in vertices {
        span=span.max(anchor.distance(result.vertex(id).ok()?.point));
    }
    if span<=tol {return None;}
    let mut moment_error=0_f64;''')
s=s.replace('for each coordinate (the box diagonal spans the picked length).','for the norm of the centre error. The final box diagonal spans\n    // any two vertices, including after a rigid placement.')
s=s.replace('dv=dv.max(error*v/(2.*length*wanted));','moment_error=moment_error.hypot(error);')
s=s.replace('let da=(stock_area-cut.area_lost-area).abs();','''dv=dv.max(moment_error*v/(span*wanted));
    let da=cut.bevel_area.abs()+residual.iter().map(|r|r.abs()).sum::<f64>();''').replace('eps*(stock_area+area)','eps*2.*stock_area')
s=s.replace('as the picked span','as the picked span')
p.write_text(s)
