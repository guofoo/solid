from pathlib import Path
import sys,subprocess,collections
r=Path(__file__).resolve().parents[1];listing=(r/'gate.list').read_text().splitlines()+(r/'corpus.list').read_text().splitlines()
for name in sys.argv[1:]:
 rows=[s for s in listing if s.split('\t')[0]==name];key=name.replace('/','~')
 if not rows:continue
 p=r/(key+'.list');p.write_text('\n'.join(rows)+'\n')
 for side in ['head','main']:
  with (r/(side+'-retry-'+key+'.tsv')).open('w') as out:
   q=subprocess.run([r/('worker-'+side),p],stdout=out,stderr=(r/(side+'-retry-'+key+'.log')).open('w'))
  print(side,name,q.returncode,flush=True)
