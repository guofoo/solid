from pathlib import Path
import subprocess
o=Path(__file__).resolve().parents[1]
req={'block-changed':[2,3,4,7,8,9,10,12,11,13],'bushing-changed':[2,3,7,8,11,12],'lever-changed':[2,5,8,9]}
with (o/'designer-extra.tsv').open('w') as log:
 for n,ids in req.items():
  subprocess.run([o/'display']+[str(o/'designer'/(n+'.solid'))+'#'+str(i) for i in ids],stdout=log,stderr=log,check=True)
  log.flush()
