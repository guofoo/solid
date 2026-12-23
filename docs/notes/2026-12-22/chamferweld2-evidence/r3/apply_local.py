from pathlib import Path
p=Path("vendor/csg_brep_model/src/ops/weld.rs")
s=p.read_text().replace('use super::{Body,','mod planar;\nuse super::{Body,')
s=s.replace('    pub distance: f64,','''    pub distance: f64,
    /// For a single planar cut, an independent integral of its change
    /// in volume and area. The stock sweeps remain for subsequent cuts.
    pub local: Option<[f64; 2]>,''')
s=s.replace('        self.volume += other.volume;','''        if other.distance == 0. { return; }
        if self.distance == 0. { *self = other; return; }
        self.local = self.local.zip(other.local).map(|(a,b)| [a[0]+b[0],a[1]+b[1]]);
        self.volume += other.volume;''').replace('        self.distance *= factors[2];','''        if scale != [1.; 3] { self.local = None; }
        self.distance *= factors[2];''')
s=s.replace('    let volume = distance * brep_area(k, stock, 1e-9)?;','''    let stock_area = brep_area(k, stock, 1e-9)?;
    let volume = distance * stock_area;
    let local = planar::local(k, stock, result, edges, snap, size, stock_area);''').replace('Ok(ChamferWeld { volume, area, distance })','Ok(ChamferWeld { volume, area, distance, local })')
p.write_text(s)
p=Path("vendor/csg_brep_model/src/engine.rs")
s=p.read_text().replace('''                        BrepOp::Place { scale, .. } => weld.scale(scale),
                        _ => {}''','''                        BrepOp::Place { scale, .. } => weld.scale(scale),
                        BrepOp::Mirror { .. } | BrepOp::Boolean { .. } => {}
                        _ => weld.local = None,''')
p.write_text(s)
p=Path("crates/engine/src/exact.rs")
s=p.read_text().replace('if mesh.fitted.standing > 0. || weld.distance > 0.', 'if mesh.fitted.standing > 0. || (weld.distance > 0. && weld.local.is_none())').replace('        if weld.distance > 0. {','''        if let Some([volume, area]) = weld.local {
            mesh.fitted.volume += volume;
            mesh.fitted.area += area;
        } else if weld.distance > 0. {''')
p.write_text(s)
