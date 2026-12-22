from pathlib import Path
for n,line in [(5,'let tolerance = xsect_tol_3d_from_zones(k, source_zone, vertex_zone);'),(9,'let mut tolerance = xsect_tol_3d_from_zones(k, edge_zone, source_zone);')]:
 p=Path(f'vendor/csg_brep/src/intersect/curve_class/p{n}.rs')
 s=p.read_text()
 assert s.count(line)==1
 s=s.replace(line,line+'''
        let '''+('mut ' if n==9 else '')+'''tolerance = if self.doing_fillets() || std::env::var_os("FIT_ALL").is_some() {
            std::env::var("FIT_'''+str(n)+'''").ok().and_then(|v| v.parse::<f64>().ok()).map_or(tolerance, |t| tolerance.min(t))
        } else { tolerance };''')
 p.write_text(s)
