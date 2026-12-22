from pathlib import Path
p=Path('vendor/csg_brep/src/intersect/curve_class/p5.rs')
s=p.read_text().replace('let tolerance = xsect_tol_3d_from_zones(k, source_zone, vertex_zone);','let tolerance = 0.5 * xsect_tol_3d_from_zones(k, source_zone, vertex_zone);').replace('                if solution.start.solution_value > tolerance {','''                if std::env::var_os("FIT_TRACE").is_some() && solution.start.solution_value > 1e-12 {
                    eprintln!("VERT {} {source_zone} {vertex_zone} {tolerance} {}", self.doing_fillets(), solution.start.solution_value);
                }
                if solution.start.solution_value > tolerance {''')
p.write_text(s)
