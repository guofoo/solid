from pathlib import Path
import runpy,sys,json,re,subprocess,os,shutil
r=Path(__file__).resolve().parents[1];o=r.parent;d=r/'step-w';d.mkdir(exist_ok=True);lib=runpy.run_path(str(r/'probes/step-quantities.py'));results={}
for name in ['import-hand-bracket','two-radii-chain','trihedral-ball-patch','rib','fillet-axial-bore','fillet-with-bore','replay-fillet','round-rim-chamfer','round-rim-fillet','all-corner','shelled-fillet','torus-side-inner','torus-side-outer','torus-side-seam','torus-revolved-arcs','torus-arcs-bore','torus-bore','torus-arcs-outer','spline-2.5','import-export-cross','import-export-frustum','import-export-ball','conical-tool-cross','cone-cross-2.2','inclined-30-4','inch-step','nurbs-loft','ph-spline']:
 src=o/'parts'/(name+'.solid')
 if not src.exists():continue
 doc=json.loads(src.read_text());target=d/(name+'.step')
 if len(doc['items'])==1 and 'imported_step' in doc['items'][0]:target.write_text(doc['items'][0]['imported_step'])
 else:
  dest=d/src.name;shutil.copy2(src,dest)
  z=subprocess.run([Path('target/release/solid').resolve(),'--export-step',target,dest],cwd=d,env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(r/'data'),SOLID_LOCK_DIR=str(r/'locks')),capture_output=True,text=True)
  if z.returncode:print(name,'no exact export',z.stderr[-90:],flush=True);continue
 try:
  q=lib['result'](target);assert len(q)==1
  n,v=q[0];results['W/'+name]=v;(r/'w-step-raw.json').write_text(json.dumps(results,indent=2));print(name,v['v'],v['area'],flush=True)
 except Exception as e:print(name,'no reference',repr(e)[:160],flush=True)
