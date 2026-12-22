from pathlib import Path
p=Path('vendor/csg_brep/src/intersect/curve_class/p9.rs')
line='        let mut tolerance = xsect_tol_3d_from_zones(k, edge_zone, source_zone);'
s=p.read_text()
assert s.count(line)==1
s=s.replace(line,line+'''
        // Trial K. A straight blend rail can run parallel to a distinct
        // stock edge. Test coincidence at coordinate rounding before the
        // merge can give both edges the geometry of the rail.
        if self.doing_fillets() {
            let a = working.evaluate_point(k, self.interval().min())?;
            let b = working.evaluate_point(k, self.interval().max())?;
            let rounding = 8.0 * f64::EPSILON * a.max_dimension().max(b.max_dimension()).max(1.0);
            if working.is_line(k, 10, rounding)?.is_some() {
                tolerance = tolerance.min(rounding);
            }
        }''')
p.write_text(s)
