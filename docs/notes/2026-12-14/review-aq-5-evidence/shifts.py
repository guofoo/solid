from pathlib import Path
import os,json,math,ast
v=Path(os.environ['V']);w=v/'windows'
x,y=ast.literal_eval([l for l in (v/'tngtrace.log').read_text().splitlines() if 'GAP curve=4' in l and 'moved=2.' in l][0].split('after=')[1])
print('angle',math.degrees(math.atan2(abs(x[0]-y[0]),abs(x[1]-y[1]))))
f=w/'old-base-tie/base-tie.solid'
ids=[]
for i in range(6):
 d=json.loads(f.read_bytes()); p=d['items'][0]['sketch']['points'][i]
 p['at'][0]=math.copysign(10.,p['at'][0])
 name=f'round-x{i+1}.solid'
 (v/'parts'/name).write_text(json.dumps(d))
 ids.append('../parts/'+name)
d=json.loads((w/'old-make-ref/make-ref.solid').read_bytes());d['items']=d['items'][:2]
i=d['items'][1];g=i['sketch'];g.pop('support');i['pick_names'][0]=None;g['part_curves']=[[1,1,1]]
i['position']=[0.,0.,0.]
for pt in g['points']:pt['at'][1]+=10.
(v/'parts'/'free.solid').write_text(json.dumps(d))
ids+=['../parts/free.solid']
(v/'traces2').write_text((v/'traces').read_text()+'\n'.join(ids)+'\n')
