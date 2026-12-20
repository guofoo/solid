from pathlib import Path as P
import subprocess as sp,os
f=P(os.environ['F'])
saved={}
try:
 for name,rev in [('sketch','623ce5a8'),('sweep','623ce5a8'),('digits','9c9bd668'),('mesh_engine','9c9bd668')]:
  p=P(f'crates/engine/src/{name}.rs')
  saved[p]=p.read_bytes()
  p.write_bytes(sp.check_output(['git','show',rev+':'+str(p)]))
 with open(f/'out.log','w')as log,open(f/'out.time','w')as time:
  sp.run(['date'],stdout=time)
  result=sp.run('cargo test --release --offline -p solid-model --test sweep_measures -- short_arcs::six_degree_round_bar_centre short_arcs::fifteen_six_degree_arcs_volume --exact'.split(),stdout=log,stderr=sp.STDOUT)
  sp.run(['date'],stdout=time)
  (f/'out.exit').write_text(str(result.returncode))
finally:
 for p,contents in saved.items():p.write_bytes(contents)
