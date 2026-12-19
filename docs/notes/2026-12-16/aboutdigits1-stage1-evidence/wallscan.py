from pathlib import Path
import json,sys
p=Path(__file__).parent
if len(sys.argv)==1:
 for k in [1,2]:
  for step in range(2,32):
   t=step/10
   d=json.load(open(p/'parts'/('F%dashell.solid'%k)))
   d['items'][-1]['shell']['thickness']=t*k;f=p/'parts'/f'wall-{k}-{step}.solid'
   f.write_text(json.dumps(d));print(f)
else:
 from math import hypot
 for l in open(p/'scan.tsv'):
  v=l.split('\t')
  if len(v)<4 or v[2]!='Shell 1':continue
  name=Path(v[0]).stem;_,k,step=name.split('-');k=int(k);t=int(step)/10
  def S(y):return 4*(8+.175*y-t*hypot(1,.175))*(4+.0875*y-t*hypot(1,.0875))
  true=(40/3*818-(40-t)/6*(S(t)+4*S((t+40)/2)+S(40)))*k**3
  if v[3]!='AP' or abs(float(v[5])-true)>.001:print(name,true,*v[3:8])
