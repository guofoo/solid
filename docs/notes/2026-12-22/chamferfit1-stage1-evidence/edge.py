from pathlib import Path
import sys
p=Path('vendor/csg_brep/src/intersect/curve_class/p9.rs')
line='        let mut tolerance = xsect_tol_3d_from_zones(k, edge_zone, source_zone);'
s=p.read_text()
assert s.count(line)==1
s=s.replace(line,line+'''
        if self.doing_fillets() {
            tolerance *= 0.5;
        }''')
p.write_text(s)
