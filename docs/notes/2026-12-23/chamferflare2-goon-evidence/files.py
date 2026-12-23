from pathlib import Path
import subprocess,resource,csv
from analyze import write
resource.setrlimit(resource.RLIMIT_CPU,(30,30))
p=Path(__file__).parent
rows=list(csv.DictReader(open(p/'hits.tsv'),delimiter='\t'))
for r in rows:
 path=r['path']
 if path.endswith('cells.txt'):
  r['action']='Run chamferend against updated 114 cells including 24 new torus removals' if r['revision']=='HEAD' else 'Main control; 24 torus removals superseded'
 elif path.endswith('.solid') or path.endswith('corpus.txt'):
  r['action']='Keep sketch coordinate'
 elif path.endswith('old_files.txt'):
  r['action']='Keep part name containing tolerance'
 elif path.endswith('chamfer_size.rs'):
  r['action']='Keep dihedral angle in comment'
 elif path.endswith('fields/tests.rs'):
  r['action']='Keep independent field rounding input'
 else:raise ValueError(path)
write('hits',rows)
out=[]
for f in subprocess.check_output(['git','diff','--name-only','bd5a8c13..HEAD'],text=True).splitlines():
 guards='source walk, clocks, temp_places' if f.endswith('.rs') else 'none'
 if f.startswith('app/'):checks='app tests compile only; review runs mass_properties:: and seven guards';guards+=', seam'
 elif f.startswith('crates/engine/'):
  checks='solid-engine crate, gate and roots'
  if 'shell' in f:checks+=', shell_documents and Loft tests'
  if 'finish' in f or 'mesh_engine' in f:checks+=', chamfer_flare, chamferend and chamfer_runs'
  if 'exact' in f:checks+=', chamfer_weld, chamfer_flare'
 elif 'chamfer_flare' in f:checks='chamfer_flare'+(', app tests compile only' if 'whole_run.rs' in f else '')
 elif 'chamfer_runs' in f:checks='chamfer_runs'
 elif 'chamferend' in f:checks='chamferend'
 elif f=='CHANGELOG.md':checks='figures checked against pairMain and pairHead, merged'
 else:raise ValueError(f)
 out.append(dict(path=f,checks=checks,appSourceGuardsDeferred=guards))
write('files',out)
print(len(rows),'hit lines',len(out),'files')
