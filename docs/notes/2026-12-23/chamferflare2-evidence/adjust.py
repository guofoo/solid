from pathlib import Path
p=Path('crates/engine/src/finish.rs')
s=p.read_text().replace('    if !c.concave {\n        for (i, end, out)', '''    // A twisted loft has no constant pair of rails to trace.
    let constant = c.segment_normals.iter().all(|(n,m)| n.dot(c.n1) > 1. - 1e-10 && m.dot(c.n2) > 1. - 1e-10);
    if !c.concave && constant {
        for (i, end, out)''')
p.write_text(s)
p=Path('crates/engine/src/finish/rails.rs')
s=p.read_text().replace('#[derive(Debug)]\n','')
a=s.index('            p.iter().all(')
b=s.index('        })\n    }',a)
s=s[:a]+'''            p.iter().all(|v|v.dot(self.normal).abs()<=EPS)
                && p.iter().any(|v|v.length()<=EPS)
                && p.iter().any(|v|v.dot(self.inward)>0.)
'''+s[b:]
p.write_text(s)
