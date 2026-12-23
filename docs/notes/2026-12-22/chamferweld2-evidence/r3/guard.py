from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops/weld/planar.rs')
s=p.read_text().replace('normal: Vec3, bevel: Vec3) -> Option<f64>', 'normal: Vec3, bevel: Vec3, axis: Vec3, height: f64, tol:f64) -> Option<f64>')
s=s.replace('        let a=clipped[0];','''        // A ray out from the selected edge may leave the material
        // but must never enter a second piece within the wedge.
        // The radial dot product is affine over the clipped face,
        // so it suffices to check every corner.
        for &p in &clipped {
            let r=p-bevel*height;
            if (r-axis*r.dot(axis)).dot(normal) < -tol {return None;}
        }
        let a=clipped[0];''').replace('cut.face(&points,normal,bevel)?','cut.face(&points,normal,bevel,along,setback*sine,tol)?')
s=s.replace('let sine=((1.-n1.dot(n2))*0.5).sqrt();','''// Projection of a leg of length Size onto the unit bisector.
    let projection=0.5*(n1-n2).length();''').replace('setback*sine','setback*projection')
s=s.replace('    let eps=64.*f64::EPSILON;','''    // Keep a rounding reserve even when large terms nearly cancel.
    let eps=64.*f64::EPSILON;''')
p.write_text(s)
p=Path('vendor/csg_brep_model/src/ops/weld.rs')
s=p.read_text().replace('    let local = planar::local(k, stock, result, snap, boundary, size, stock_area);','''    // Below the resolution of the carrier comparison retain the
    // original corner bound. Subtracting two integrals there can
    // introduce more noise than the whole displacement.
    let local = if distance > 128. * f64::EPSILON * size.max(1.) {
        planar::local(k, stock, result, snap, boundary, size, stock_area)
    } else { None };''')
p.write_text(s)
