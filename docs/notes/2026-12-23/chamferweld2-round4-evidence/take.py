from pathlib import Path
from sys import argv
mode=argv[1]
p=Path('vendor/csg_brep_model/src/ops/weld.rs')
if mode=='free':p=Path('crates/engine/src/exact.rs')
if mode=='area':p=Path('crates/engine/src/mesh_engine.rs')
s=p.read_text()
if mode=='free':s=s.replace('let weld = properties.chamfer_weld;', 'let mut weld = properties.chamfer_weld; weld.local = None; weld.distance = 0.;')
if mode=='area':s=s.replace('picks.spread.area += change *', 'picks.spread.area += 0. * change *')
if mode=='gap':s=s.replace('let shift = p.distance(q);', 'let shift = (p.y - q.y).abs();')
if mode=='old':
 i=s.index('        if gap <= zone\n');e=s.index('            distance = distance.max(gap + rounding);',i)
 s=s[:i]+'''        if gap <= zone {
'''+s[e:]
 s=s.replace('distance = separation(k, result, Some(&boundary.corners), distance)?;', '')
if mode=='skin':
 i=s.index('    let local = if distance')
 e=s.index('    let area = edge_strips',i)
 s=s[:i]+'    let local = None;\n'+s[e:]
assert s!=p.read_text()
p.write_text(s)
