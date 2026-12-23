import os,subprocess,pathlib
s=os.environ['S']
for name in ['display','threshold']:
 assert not subprocess.check_output(['git','status','--short'])
 p=pathlib.Path('crates/engine/src/'+('display.rs' if name=='display' else 'topology.rs'))
 src=p.read_text()
 try:
  if name=='display':p.write_bytes(subprocess.check_output(['git','show','c8f870f0:'+str(p)]))
  else:p.write_text(src.replace('PLANAR_CREASE_DEG: f64 = 0.05;', 'PLANAR_CREASE_DEG: f64 = 30.;'))
  pathlib.Path(s+'/back-'+name+'.diff').write_bytes(subprocess.check_output(['git','diff']))
  if name=='display':
   for label,args in [('lib-display',['-p','solid-engine','--lib']),('out-display',['-p','solid-model','--test','planar_triangles','--test','scale_stock','--no-fail-fast'])]:
    subprocess.run(['bash',s+'/run.sh',label,'cargo','test','--release','--offline']+args)
  subprocess.run(['bash',s+'/probe.sh','trial','norm' if name=='display' else 'witness','-back'],check=True)
 finally:
  p.write_text(src)
  assert not subprocess.check_output(['git','status','--short'])
