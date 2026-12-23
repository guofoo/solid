from pathlib import Path
import os
src=(Path(os.environ['E'])/'probes/review_ds_probe.rs').read_text().splitlines()
def take(a,b):return '\n'.join(src[a-1:b])+'\n'
p=Path('crates/model/tests/chamfer_weld')
s=take(141,387).replace('Section::from_poly','polygon').replace('Some(polygon(&self.poly_points(s).unwrap()))','Some(polygon(&self.poly_points(s).unwrap()))').replace('build_exact','built').replace('P2','Point').replace('MyStock','Prism').replace('Hand','Figures')
s=s[:s.index('    fn height')]+s[s.index('    fn poly_points'):]
s=s.replace('self.section(s).unwrap().prism(h, x_off)','{ let mut f=self.section(s).unwrap().prism(h);f.c[0]+=x_off;f }').replace('.prism(h, 0.)','.prism(h)')
(p/'prisms.rs').write_text('//! Review DS sections, including the two scale controls.\nuse super::*;\nuse super::contact::{polygon, Table};\n'+s)
print(s[-130:])
