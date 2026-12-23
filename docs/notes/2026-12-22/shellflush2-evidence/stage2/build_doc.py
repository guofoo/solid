import os
from pathlib import Path
D=Path(os.environ['D'])
s=(D/'ends.rs').read_text()
s='use super::cases::{Case, Shape::*};\n'+s[:s.index('#[test]')].replace('use std::fs;','').replace('use std::time::Duration;','')+'''pub fn recipe(case: Case) -> solid_engine::Solid {
    let Case { shape:kind, slope:k, inset:g, length:w, width:l, height:h, wall:t }=case;
    let mut d=Document::new();
    let x=case.right();
'''+s[s.index('    let mut b = match kind'):s.index('    let s = d.tagged_solid')]+'''    d.tagged_solid_of(id).unwrap()
}
'''
s=s[:s.index('    let mut y =')]+'''    let y=if case.half(){35.}else{0.};
'''+s[s.index('    let right ='):]
s=s.replace('[right - width / 2., y]', '[right-w/2.,y]').replace('[width, depth]', '[w,l]').replace('kind.starts_with("mirror")','matches!(kind,MirrorX|MirrorY)').replace('!matches!(kind, "none" | "top")','case.open_bottom()').replace('matches!(kind, "top" | "both")','case.open_top()')
for key in ['loft','draft','draftcut','chamfer','reverse','wedge','bare','rib','cylinder','two','pocket','mirrorX']:
 s=s.replace('"'+key+'"',{'two':'TwoSlopes','draftcut':'DraftCut'}.get(key,key[0].upper()+key[1:]))
s=s.replace('    if kind == DraftCut {','    // Draft narrows all four sides. A triangular cut after adding the\n    // step gives the same slope on just the right face.\n    if kind == DraftCut {')
(Path(os.environ['S'])/'shell_flush/document.rs').write_text(s)
