from pathlib import Path
import os
w=Path(os.environ['W'])
src=Path('vendor/csg_brep_model/src')
p=src/'ops.rs'
t=p.read_text()
i=t.index('/// Moves a body: rotation')
j=t.index('    let (sx, cx)',i)
k=t.index('    let placement',j)
t=t[:i]+'''fn placement_axes(rotate: [f64; 3]) -> ([f64; 3], [f64; 3], [f64; 3]) {
'''+t[j:k]+'''    let z = [cz * sy * cx + sz * sx, sz * sy * cx - cz * sx, cy * cx];
    (x, y, z)
}

'''+t[i:j]+'''    let (x, y, _) = placement_axes(rotate);
'''+t[k:]
p.write_text(t)
p=src/'ops/weld.rs'
t=p.read_text()
t=t.replace('/// The skin swept',(w/'planes').read_text()+'/// The skin swept').replace('Option<[f64; 2]>','Option<Planes>').replace('in volume and area.', 'in volume, area and first moment.').replace('[a[0] + b[0], a[1] + b[1]]','a.plus(b)')
i=t.index('    pub(crate) fn add_copy')
j=t.index('        self.distance *=',i)
t=t[:i]+'''    pub(crate) fn mirror(&mut self, normal: [f64; 3], center: [f64; 3], keep: bool) {
        let original = *self;
        if let Some(p) = &mut self.local {
            for i in 0..3 {
                if normal[i] != 0. {
                    p.moment[i] = 2. * center[i] * p.volume - p.moment[i];
                }
            }
        }
        if keep {
            self.include(original);
        }
    }

    pub(crate) fn place(&mut self, at: [f64; 3], rotate: [f64; 3], scale: [f64; 3]) {
        let mut factors = scale.map(f64::abs);
        factors.sort_by(f64::total_cmp);
        if factors[0] != factors[2] {
            self.local = None;
        } else if let Some(p) = &mut self.local {
            p.place(at, rotate, scale);
        }
'''+t[j:]
t=t.replace('.filter(|c| c[0] <= volume)', '.filter(|(_, cost)| *cost <= volume).map(|(p, _)| p)')
p.write_text(t)
p=src/'ops/weld/planar.rs'
t=p.read_text().replace('Option<[f64; 2]>','Option<(super::Planes, f64)>').replace('    let mut residual', '    let mut lost = 0.;\n    let mut residual').replace('        residual.push(face_area(k, stock, f, 1e-9).ok()? - removed);','        lost += removed;\n        residual.push(face_area(k, stock, f, 1e-9).ok()? - removed);').replace('    // Charge absolute','    let area = stock_area - lost + cut.bevel_area;\n    // Charge absolute')
i=t.index('    // A signed volume discrepancy')
j=t.index('    for (i, o)',i)
t=t[:i]+'''    // Preserve the at-cut test for preferring the skin when the
    // subtraction loses resolution. Its cost is not the final charge.
    let mut moment = [0.; 3];
'''+t[j:]
t=t.replace('        let error = ((c0', '        moment[i] = o * wanted + (c0[i] - o) * v0 - cut.moment[i];\n        let error = ((c0')
t=t.replace('    Some([dv + eps * (v0 + cut.work), da + eps * 2. * stock_area])','''    let planes = super::Planes {
        volume: wanted,
        area,
        moment,
        volume_rounding: eps * (v0 + cut.work),
        area_rounding: eps * 2. * stock_area,
        face_bound: da,
    };
    Some((planes, dv + planes.volume_rounding))''')
p.write_text(t)
p=src/'engine.rs'
t=p.read_text().replace('''BrepOp::Mirror { keep: true, plane, center } => {
                            if weld.local.is_some() {
                                let n = mirror_normal(plane);''','''BrepOp::Mirror { keep, plane, center } => {
                            let n = mirror_normal(plane);
                            if keep && weld.local.is_some() {''').replace('''weld.add_copy();
                        }
                        BrepOp::Place { scale, .. } => weld.scale(scale),
                        BrepOp::Mirror { .. } => {}''','''weld.mirror(n, center, keep);
                        }
                        BrepOp::Place { at, rotate, scale } => weld.place(at, rotate, scale),''')
p.write_text(t)
p=src/'ops/weld.rs'
t=p.read_text().replace('Planes','Reference').replace('Mass properties of the intended cut.', 'Mass properties in the frame of the current body.').replace('    pub volume_rounding:', '''    /// For a non-planar cut we can only transport the kernel integral.
    /// Its drift under the move is additional to the whole-skin bound.
    pub needs_skin: bool,
    pub volume_rounding:''').replace('        self.volume += other.volume;', '        self.needs_skin |= other.needs_skin;\n        self.volume += other.volume;',1)
i=t.index('    /// For a single planar cut')
j=t.index('    pub local:',i)
t=t[:i]+'''    /// A plane integral, or the integral before a rigid motion when
    /// there is no planar solution. Cleared by cuts and intersections.
'''+t[j:]
i=t.index('    pub(crate) fn include')
t=t[:i]+'''    // Use the actual change of frame even with the skin bound. An
    // open trim contributes z n_z dA to volume and z² n_z dA / 2 to
    // first moment. A diagonal times the original volume allowance
    // alone cannot pay for moving two such shells far apart.
    pub(crate) fn before_motion(&mut self, k: &Kernel, body: &Body) {
        if self.distance == 0. || self.local.is_some() {
            return;
        }
        let mut copy = body.clone();
        if let Ok((volume, centre)) = crate::query::volume_centre(k, &mut copy) {
            if let Ok(area) = brep_area(k, &mut copy, 1e-9) {
                if volume > 0. {
                    self.local = Some(Reference {
                        volume,
                        area,
                        moment: centre.map(|x| x * volume),
                        needs_skin: true,
                        volume_rounding: 0.,
                        area_rounding: 0.,
                        face_bound: 0.,
                    });
                }
            }
        }
    }

'''+t[i:]
p.write_text(t)
p=src/'ops/weld/planar.rs'
t=p.read_text().replace('super::Planes','super::Reference').replace('        volume: wanted,','        volume: wanted,\n        needs_skin: false,')
p.write_text(t)
p=src/'engine.rs'
t=p.read_text().replace('b.chamfer_weld.local.is_some()', 'b.chamfer_weld.distance > 0.').replace('''                    let mut weld = prev.chamfer_weld;
                    match step.op {''','''                    let mut weld = prev.chamfer_weld;
                    if separated || matches!(step.op, BrepOp::Mirror { .. } | BrepOp::Place { .. }) {
                        weld.before_motion(&self.kernel, &prev.body);
                    }
                    match step.op {''')
p.write_text(t)
src=Path('crates/engine/src')
p=src/'exact.rs'
t=p.read_text()
i=t.index('        if mesh.fitted.standing > 0. || (weld.distance')
j=t.index('            // N-694.',i)
t=t[:i]+'''        let skin = weld.distance > 0. && weld.local.is_none_or(|p| p.needs_skin);
        if mesh.fitted.standing > 0. || skin {
            mesh.fitted.edges = crate::finish_spread::area_and_edges(&source)[1];
        }
        if let Some(p) = weld.local {
            // N-733. Compare in the frame of the integral Properties
            // will actually use. A turn or separation changes the flux
            // through a welded trim. Volume can even cancel exactly
            // between two copies while their first moments do not.
            let dv = (volume - p.volume).abs() + p.volume_rounding;
            let da = (area - p.area).abs().max(p.face_bound) + p.area_rounding;
            let dc = (0..3).map(|i| (centre[i] - p.moment[i] / p.volume).abs()).fold(0., f64::max);
            let span = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt();
            mesh.fitted.weld_centre = dc + 2. * span * p.volume_rounding / p.volume;
            // Independent of fitted trims elsewhere on the stock.
            mesh.fitted.weld_volume = dv;
            mesh.fitted.area += da;
        }
        if skin {
'''+t[j:]
p.write_text(t)
p=src/'digits.rs'
t=p.read_text().replace('    pub(crate) standing: f64,','''    pub(crate) standing: f64,
    /// Difference from a carried integral. Its centre allowance is
    /// measured separately, so only the other errors use the diagonal.
    pub(crate) weld_volume: f64,
    pub(crate) weld_centre: f64,''').replace(' + distance * self.area.abs()',' + distance * self.area.abs() + self.fitted.weld_volume')
t=t.replace('        (volume > 0.).then(|| 2. * error * self.size() / volume)','''        (volume > 0.).then(|| self.moment_error(error, volume))
    }

    fn moment_error(&self, error: f64, volume: f64) -> f64 {
        2. * (error - self.fitted.weld_volume) * self.size() / volume + self.fitted.weld_centre''').replace('2. * volume.error * self.size() / volume.value.abs()', 'self.moment_error(volume.error, volume.value.abs())')
p.write_text(t)
