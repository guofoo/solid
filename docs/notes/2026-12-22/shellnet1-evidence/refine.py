from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops/cone_net.rs')
s=p.read_text()
s=s.replace('impl ConeNet {','''pub(super) struct Bound {
    pub distance: f64,
    pub angle: f64,
    pub spacing_angle: f64,
}

impl Bound {
    // Only the excess over the storage allowance spends the shared
    // angular budget. This is never a credit against generator error.
    pub fn charge(&self) -> f64 {
        (self.angle - self.spacing_angle).next_up().max(0.)
    }
}

impl ConeNet {''')
s=s.replace('Option<(f64, f64)> {','Option<Bound> {',1)
s=s.replace('        for u in &us {','''        let mut place = 0f64;
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        let axis = [self.axis.x, self.axis.y, self.axis.z].map(I::from);
        let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        let axis = axis.map(|x| x / len);
        for u in &us {''')
s=s.replace('                let (pd, pa) = self.patch([x, y, z], w)?;', '''                let h=[x,y,z];
                let axial = dot(&h, &axis.map(Poly::constant));
                // Positive weights put every height in the hull of the
                // dehomogenised heights. Take the full face, never just
                // the short knot span under test. For place use only real
                // points (corners of clipped patches), not control handles.
                for (i, &weight) in w.c.iter().enumerate() {
                    let height = axial.c[i] / weight;
                    low = low.min(height.0);
                    high = high.max(height.1);
                }
                for i in [0, p] {
                    for j in [0, q] {
                        for (coord, origin) in h.iter().zip([self.origin.x, self.origin.y, self.origin.z]) {
                            let x=I::from(origin)+coord.get(i,j)/w.get(i,j);
                            place=place.max(x.0).max(-x.1);
                        }
                    }
                }
                let (pd, pa) = self.patch(h, w, axial, axis)?;''')
s=s.replace('        Some((d, a))','''        // The larger of the cone's axial and radial legs is the width
        // (0.3284 mm on the 2 mm Shell). One spacing covers two rounded
        // endpoints. Round this allowance down, the width up.
        let width = ((high-low).next_up()*self.slope.abs().max(1.)).next_up();
        let spacing_angle = ((place.next_up()-place)/width).next_down();
        if !(width.is_finite() && width>0. && (0.0..0.5).contains(&spacing_angle)) {return None}
        Some(Bound { distance:d, angle:a, spacing_angle })''')
s=s.replace('fn patch(&self, h: Vector, w: Poly)', 'fn patch(&self, h: Vector, w: Poly, z:Poly,axis:[I;3])')
i=s.index('        let axis =',s.index('fn patch'))
j=s.index('        let r: Vector',i)
s=s[:i]+s[j:]
p.write_text(s)
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
i=s.index('    for (ii,b)')
j=s.index('    let why = || {',i)
s=s[:i]+s[j:]
i=s.index('    let Some((nd, na))')
j=s.index('    Ok(Some((max_d, max_a)))',i)
s=s[:i]+'''    let Some(bound) = check.bound(&net, [dom.min().x, dom.max().x, dom.min().y, dom.max().y])
    else { return Ok(None) };
    if bound.distance > budget_d || bound.charge() > budget_a {
        return Ok(None);
    }
    max_a = max_a.max(bound.charge());
    max_d = max_d.max(bound.distance);
'''+s[j:]
i=s.index('                Ok(Some(ParentRef {',s.index('if slope.abs() < ANGLE {',s.index('fn build_parent_ref')))
j=s.index('        SurfaceKind::SurfOfRevolution(rev) => {',i)
s=s[:i]+'''                let normal = n_perp * (1.0 / n_perp.length());
                let kappa = c.sign / radius;
                // Cone::evaluate_rows keeps the rational derivatives even
                // when replacing the point by its analytic evaluation.
                let Some((pd, pa)) = nurb_bound_against_cylinder(
                    k, source, parent, mid, normal, axis, kappa, 0., DIST, ANGLE,
                )? else { return Ok(None) };
                Ok(Some(ParentRef {
                    surface: RefSurface::Cylinder { mid, normal, axis, kappa },
                    dist_bound: pd,
                    ang_bound: pa,
                }))
            } else {
                let Some(net) = face_nurb(k, source, parent)? else { return Ok(None) };
                let check = cone_net::ConeNet {
                    origin: c.origin, axis: c.axis, radius, slope, sign: c.sign,
                    wall: 0., material: mat_sign,
                };
                let dom = face.uv_domain;
                let Some(bound) = check.bound(&net, [dom.min().x, dom.max().x, dom.min().y, dom.max().y])
                else { return Ok(None) };
                if bound.distance > DIST || bound.charge() > ANGLE {
                    return Ok(None);
                }
                Ok(Some(ParentRef {
                    surface: RefSurface::Cone {
                        origin: c.origin,
                        axis: c.axis,
                        radius,
                        slope,
                        sign: c.sign,
                    },
                    dist_bound: bound.distance,
                    ang_bound: bound.charge(),
                }))
            }
        }
'''+s[j:]
s=s.replace(' (0 for analytic primitives).','.',1).replace('/// Whole-face upper bound on ||n_parent x n_surface|| (0 for analytic primitives).','/// Whole-face angular charge after any storage allowance.')
p.write_text(s)
