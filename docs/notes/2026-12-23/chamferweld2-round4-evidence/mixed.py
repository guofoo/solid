from pathlib import Path
src=Path('vendor/csg_brep_model/src')
p=src/'ops.rs'
t=p.read_text().replace('pub use weld::ChamferWeld;', 'pub use weld::{ChamferWeld, Reference as WeldReference};')
p.write_text(t)
p=src/'ops/weld.rs'
t=p.read_text().replace('#[derive(Clone, Copy, Debug)]','#[derive(Clone, Copy, Debug, Default)]',1).replace('    fn plus(mut self','    pub(crate) fn plus(mut self')
i=t.index('    pub(crate) fn before_motion')
j=t.index('    pub(crate) fn include',i)
t=t[:i]+'''    pub(crate) fn reference(&self, k: &Kernel, body: &Body) -> Option<Reference> {
        if let Some(p) = self.local {
            return Some(p);
        }
        let mut copy = body.clone();
        let (volume, centre) = crate::query::volume_centre(k, &mut copy).ok()?;
        let area = brep_area(k, &mut copy, 1e-9).ok()?;
        (volume > 0.).then_some(Reference {
            volume,
            area,
            moment: centre.map(|x| x * volume),
            needs_skin: true,
            ..Reference::default()
        })
    }

'''+t[j:]
p.write_text(t)
p=src/'ops/weld/planar.rs'
t=p.read_text().replace('    fn face(&mut self, points: &[Vec3], normal: Vec3, bevel: Vec3, axis: Vec3, height: f64, tol: f64) -> Option<f64> {','''    fn face(
        &mut self,
        points: &[Vec3],
        normal: Vec3,
        bevel: Vec3,
        axis: Vec3,
        height: f64,
        tol: f64,
    ) -> Option<f64> {''')
p.write_text(t)
p=src/'engine.rs'
t=p.read_text().replace('!step.inputs.iter().all(|key| self.bodies.get(key).is_some_and(|b| b.chamfer_weld.distance > 0.))','!step.inputs.iter().any(|key| self.bodies.get(key).is_some_and(|b| b.chamfer_weld.distance > 0.))')
t=t.replace('            let separated = self.separated_union(step);\n','')
t=t.replace('''                    if separated || matches!(step.op, BrepOp::Mirror { .. } | BrepOp::Place { .. }) {
                        weld.before_motion(&self.kernel, &prev.body);
                    }''','''                    if weld.distance > 0. && matches!(step.op, BrepOp::Mirror { .. } | BrepOp::Place { .. }) {
                        weld.local = weld.reference(&self.kernel, &prev.body);
                    }''')
t=t.replace('                        BrepOp::Boolean { .. } if separated => {}\n','')
t=t.replace('            let chamfer_unmeasured = inherited_unmeasured', '''            // The reference must cover the entire Union, including
            // operands that have no weld of their own. If any integral
            // is unavailable retain just the unsigned stock sweeps.
            if self.separated_union(step) {
                self.chamfer_weld.local = step.inputs.iter().try_fold(ops::WeldReference::default(), |sum, key| {
                    let input = &self.bodies[key];
                    Some(sum.plus(input.chamfer_weld.reference(&self.kernel, &input.body)?))
                });
            }
            let chamfer_unmeasured = inherited_unmeasured''')
p.write_text(t)
src=Path('crates/engine/src')
p=src/'exact.rs'
t=p.read_text().replace('            let dc = (0..3).map(|i| (centre[i] - p.moment[i] / p.volume).abs()).fold(0., f64::max);','''            // The view may still rotate the root. Its single centre
            // allowance must bound every projection of this error.
            let dc = (0..3).map(|i| centre[i] - p.moment[i] / p.volume).fold(0., f64::hypot);''')
p.write_text(t)
p=src/'digits.rs'
t=p.read_text()
i=t.index('        self.exact.then(|| {',t.index('pub fn volume_error('))
j=t.index('    /// How far [`Mesh::area`]',i)
t=t[:i]+'''        self.exact.then(|| self.base_volume_error() + self.fitted.weld_volume)
    }

    // Keep this separate even when the weld dominates the total. The
    // centre pays for these errors and its own measured displacement.
    fn base_volume_error(&self) -> f64 {
        let [lo, hi] = self.bounds();
        let (reach, size) = crate::finish_spread::reach_and_size(lo, hi);
        let distance = crate::finish_spread::rounding(reach, 0.) + self.fitted.standing;
        EXACT_VOLUME_ERROR * self.integrated_area() * size + self.fitted.volume + distance * self.area.abs()
    }

'''+t[j:]
t=t.replace('''        let error = self.volume_error()?;
        (volume > 0.).then(|| self.moment_error(error, volume))''','''        (self.exact && volume > 0.).then(|| self.moment_error(self.base_volume_error(), volume))''').replace('2. * (error - self.fitted.weld_volume)', '2. * error')
t=t.replace('        let volume = self.shown_volume(sketch_miss);\n        let (added, moment, _) = if self.exact { (0., [0.; 3], 0.) } else { self.facets.unwrap_or_default().shortfall(self.centre) };','''        let volume = if self.exact {
            Bounded { value: self.volume, error: self.base_volume_error() + self.sketch_spread(sketch_miss).0 }
        } else {
            self.shown_volume(sketch_miss)
        };
        let (added, moment, _) = if self.exact { (0., [0.; 3], 0.) } else { self.facets.unwrap_or_default().shortfall(self.centre) };''')
p.write_text(t)
