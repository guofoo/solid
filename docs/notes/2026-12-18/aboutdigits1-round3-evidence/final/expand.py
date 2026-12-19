from pathlib import Path
import os,json
p=Path(os.environ['PROBE'])
b=Path(os.environ['BU'])
folder=p/'floor'
folder.mkdir(exist_ok=True)
with (p/'floor.list').open('w') as out:
 for k in [0.01,1,100]:
  for ratio in [1e-5,2e-5,5e-5,1e-4,2e-4,5e-4,1e-3,2e-3,5e-3,1e-2]:
   for kind,ns in [('Box',[1,2,3]),('Loft',[2,3]),('Turn',[1]),('LocalCone',[1]),('LocalSoft',[1]),('Copies',[3,1,2])]:
    for n in ns:
     f=p/'parts'/f'{kind}-{n}-{k}-1e-5.solid' if kind in ['Box','Loft'] else b/'parts'/f'{kind}-{k}-{n}.solid'
     d=json.loads(f.read_text())
     last=d['items'][-1]
     last['shell']['thickness']=ratio*((84 if kind=='Copies' else 24)*k)
     name=folder/f'{kind}-{n}-{k}-{ratio:g}.solid'
     name.write_text(json.dumps(d))
     print(name,last['id'],sep='\t',file=out)
