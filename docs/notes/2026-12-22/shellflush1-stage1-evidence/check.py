from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops.rs')
s=p.read_text().replace('    if volume > t * area {','    eprintln!("MASS {volume} {area} {}", t*area);\n    if volume > t * area {')
i=s.index('fn crossing(')
a=s[:i]
s=s[i:].replace('    for p in samples {','    eprintln!("CROSS {} {chord} {slack}",samples.len());\n    for p in samples {',1).replace('        if wall < t - slack','        eprintln!("WALL {p:?} {wall}");\n        if wall < t - slack',1)
p.write_text(a+s)
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
i=s.index('    // A shared trim vertex')
j=s.index('    // Each selected face',i)
s=s[:i]+s[j:]
s=s.replace('    let cull_limit = t - 0.5 * DIST;','    eprintln!("VERIFY {} {} {} {}",inner.len(),seen_edges.len(),samples.len(),kept_parents.len());\n    let cull_limit = t - 0.5 * DIST;')
p.write_text(s)
