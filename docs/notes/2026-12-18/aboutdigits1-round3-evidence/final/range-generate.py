from pathlib import Path
import os,json
p=Path(os.environ['PROBE'])
b=Path(os.environ['BU'])
folder=p/'range'
folder.mkdir(exist_ok=True)
with (p/'range.list').open('w') as out:
 for kind,ns in [('Box',[1,2,3]),('Loft',[2,3]),('Copies',[3,1,2]),('LocalSoft',[1]),('Turn',[1]),('LocalCone',[1])]:
  for k in [0.01,1,100]:
   for w in [0.05,0.06,0.1,0.2,0.5,1,2,5]:
    if w>=k*dict(Turn=10,LocalCone=6).get(kind,6):continue
    for n in ns:
     f=p/'parts'/f'{kind}-{n}-{k}-1e-5.solid' if kind in ['Box','Loft'] else b/'parts'/f'{kind}-{k}-{n}.solid'
     d=json.loads(f.read_text())
     last=d['items'][-1]
     last['shell']['thickness']=w
     name=folder/f'{kind}-{n}-{k}-{w:g}.solid'
     name.write_text(json.dumps(d))
     print(name,last['id'],sep='\t',file=out)
