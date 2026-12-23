from pathlib import Path
d=Path('crates/engine/src/shell')
p=d/'mitres.rs'
s=p.read_text()
for needle,word in [('if supports.iter().all(|&s| s) {','convex'),('if square {\n        return Some(Offset::Erode);','square')]:
 assert s.count(needle)==1
 s=s.replace(needle,needle.split('{')[0]+'{\n        eprintln!("TRACE '+word+'");'+needle.split('{')[1])
p.write_text(s)
p=d.with_suffix('.rs')
s=p.read_text().replace('            body.tags =','            eprintln!("TRACE direct");\n            body.tags =').replace('    let mut difference = Construction::Difference','    if prism_tool.is_some(){eprintln!("TRACE prism");}\n    let mut difference = Construction::Difference').replace('            let offset = mitres::cutter','            eprintln!("TRACE cutter");\n            let offset = mitres::cutter')
p.write_text(s)
