from pathlib import Path
f=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=f.read_text().replace('//! faces on the same analytic support obey the offset equation everywhere.', '''//! faces on the same analytic support obey the offset equation everywhere.
//! The bounded route checks a common reference over the face UV boxes.
//! Plane and cylinder splines use both net tangents. For a revolution
//! against a cone we check both the generator and the stored net (distance,
//! oriented normal). The pair shares 1e-6 mm and 1e-10 rad, plus one
//! coordinate spacing per net divided by its own meridian width. These
//! are bounds on the mathematical surfaces stored in doubles, not on the
//! noise of individual floating-point derivative evaluations. The quick
//! cone/sphere/torus comparisons and rolling and rim tests are carrier
//! tests and do not certify the normals of their rational nets.
#[path = "cone_net.rs"]
mod cone_net;''')
i=s.index('    Ok(Some((max_d, max_a)))',s.index('fn rev_bound_against_cone('))
s=s[:i]+'''    // Use the same cone as the generator, on the net the kernel actually
    // differentiates. Charge the larger of the two bounds, never their sum.
    let Some(net) = face_nurb(k, body, id)? else { return Ok(None) };
    let check = cone_net::ConeNet { origin, axis, radius, slope, sign, wall, material: mat_sign };
    let Some((nd, na)) = check.bound(&net, [dom.min().x, dom.max().x, dom.min().y, dom.max().y])
    else { return Ok(None) };
    // Measure the full face, never one knot interval or a subdivision.
    // The larger of the axial and radial legs is the bevel width (0.3284
    // mm on the 2 mm Shell). One spacing covers two half-spacing endpoint
    // errors. Only the net gets this allowance. Carry the excess to the
    // shared angle budget just like the generator's angular error.
    let a = segs.first().unwrap().0[0];
    let b = *segs.last().unwrap().0.last().unwrap();
    let width = (b - a).dot(axis).abs() * slope.abs().max(1.);
    let place = a.max_dimension().max(b.max_dimension());
    let spacing = (place.next_up() - place) / width;
    eprintln!("BOUND {origin:?} {wall} {nd:e} {na:e} {spacing:e} {budget_a:e} {max_a:e}");
    if !(width > 0. && spacing < 0.5 && nd <= budget_d && na - spacing <= budget_a) {
        return Ok(None);
    }
    max_a = max_a.max(na - spacing);
    max_d = max_d.max(nd);
'''+s[i:]
f.write_text(s)
