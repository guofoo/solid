from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops/weld/planar.rs')
s=p.read_text().replace('on polyhedral stock.', 'whose cut is polyhedral.')
s=s.replace('use makepad_csg_brep::math::Vec3;', '''use makepad_csg_brep::math::{Vec3,Point3};
use makepad_csg_brep::query::api_queries::{edge_bounding_box,face_bounding_box};''')
s=s.replace('    for id in p1::edges(stock, None).ok()? {','''    // Curves can stay outside the removed wedge. A linear functional
    // on a box takes its maximum at a corner, so the whole trim (and
    // its chord) then lies on the kept side. No flattening in the cut.
    let outside = |lo:Point3, hi:Point3| {
        let extreme=|a,b,n| if n>=0. {b} else {a};
        let p=Point3::new(extreme(lo.x,hi.x,bevel.x),extreme(lo.y,hi.y,bevel.y),extreme(lo.z,hi.z,bevel.z));
        (p-origin).dot(bevel)<=tol
    };
    let mut curved=false;
    for id in p1::edges(stock, None).ok()? {''')
s=s.replace('if !matches!(edge::curve(stock, id).ok()??.kind(), CurveKind::Line(_)) {\n            return None;', '''if !matches!(edge::curve(stock, id).ok()??.kind(), CurveKind::Line(_)) {
            let bb=edge_bounding_box(k,stock,id,true).ok()?;
            if !outside(bb.min(),bb.max()){return None;}
            curved=true;''')
s=s.replace('        let (_, normal) = old.plane?;', '''        let Some((_,normal))=old.plane else {
            let bb=face_bounding_box(k,stock,f,true).ok()?;
            if !outside(bb.min(),bb.max()){return None;}
            residual.push(face_area(k,stock,f,1e-9).ok()?);
            curved=true;
            continue;
        };''')
s=s.replace('    let eps = 64. * f64::EPSILON;', '''    // Uncut curved faces also have the stock integral's accuracy.
    let eps = if curved { 1e-9 } else { 64. * f64::EPSILON };''')
p.write_text(s)
p=Path('vendor/csg_brep_model/src/ops/weld.rs')
s=p.read_text().replace('planar::local(k, stock, result, snap, boundary, size, stock_area)','planar::local(k, stock, result, snap, boundary, size, stock_area).filter(|c|c[0] <= volume)')
p.write_text(s)
p=Path('crates/model/tests/chamfer_weld/main.rs')
s=p.read_text().replace('if !stock.curved && matches!(feature,','if matches!(feature,').replace('sweep=0.5*h*((u-x)*angle.sin()-(v-y)*angle.cos()).abs();','''sweep=if stock.curved {
                    // On an arc the hand integral above supplies the actual loss.
                    (f.v-v.value).abs()/(copies*1e-5)
                }else{0.5*h*((u-x)*angle.sin()-(v-y)*angle.cos()).abs()};''')
p.write_text(s)
