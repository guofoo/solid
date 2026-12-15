from drive import *
import collections,csv
def get(folder,stage):
 return json.loads((folder/(stage+'.solid')).read_text())['items'][-1]['sketch']
def number(x):return ('%.6f'%x).rstrip('0').rstrip('.') if abs(x)>=.0000005 else '0'
def pair(q):return ','.join(map(number,q))
def corners(s):return '; '.join(pair(v) for v in list(coords(s).values())[:4])
def panel(f,s):
 pts=list(coords(s).values())
 if f.key[0]=='P':return list(map(number,pts[0]))
 if f.key=='K':return [corners(s)]
 if f.circle:return list(map(number,pts[0]+[2*s['curves'][0]['radius']]))
 axes=list(zip(*pts[:4]))
 if any(len(set(map(number,axis)))!=2 for axis in axes):return [corners(s)]
 return [number((min(v)+max(v))/2) for v in axes]+[number(max(v)-min(v)) for v in axes]
def check(s,base,allowed=None):
 pts=coords(s)
 curves={c['id']:c for c in s['curves']}
 def ends(idx):
  c=curves[idx]
  return pts[c['a']],pts[c['b']]
 def length(idx):
  if 'radius' in curves[idx]:return 2*curves[idx]['radius']
  return math.dist(*ends(idx))
 def on(p,i):
  (ax,ay),(bx,by)=ends(i)
  x,y=p
  return ((x-ax)*(by-ay)-(y-ay)*(bx-ax))/length(i)
 residual=[0]
 for ref in s.get('part_curves',[]):
  c=curves[ref[0]]
  for k in ['a','b']:residual.append(math.dist(pts[c[k]],coords(base)[c[k]]))
 for c in s['constraints']:
  t=c['type']
  i=c.get('curve')
  a,b=c.get('a'),c.get('b')
  p=c.get('point')
  if t=='horizontal' or t=='vertical':
   v,w=ends(i)
   err=v[int(t=='horizontal')]-w[int(t=='horizontal')]
  elif t=='coincident':err=math.dist(pts[a],pts[b])
  elif t=='fix':err=math.dist(pts[p],coords(base).get(p,pts[p]))
  elif t=='equal':err=length(a)-length(b)
  elif t=='symmetric':
   residual.append(on([(m+n)/2 for m,n in zip(pts[a],pts[b])],i))
   u,v=ends(i)
   err=sum((m-n)*(q-r) for m,n,q,r in zip(u,v,pts[a],pts[b]))/length(i)
  elif t in ('diameter','length','radius'):err=length(i)/(2 if t=='radius' else 1)-c['value']
  elif t=='distance':err=math.dist(pts[a],pts[b])-c['value']
  elif t=='point_on':err=on(pts[p],i) if 'a' in curves[i] else math.dist(pts[p],pts[curves[i]['center']])-curves[i]['radius']
  elif t=='distance_to_line':err=abs(on(pts[p],i))-c['value']
  elif t=='midpoint':err=math.dist(pts[p],[(v+w)/2 for v,w in zip(*ends(i))])
  elif t in ('translation_x','translation_y'):
   axis=int(t=='translation_y')
   err=pts[b][axis]-pts[a][axis]-c['value']
  else:raise ValueError(c)
  residual.append(abs(err))
 changes=[]
 for c in base['constraints']:
  if c not in s['constraints']:
   nxt=next((d for d in s['constraints'] if d['id']==c['id']),None)
   assert allowed and nxt and dict(c,value=float(allowed))==nxt,(c,nxt)
   changes.append(str(c['id']))
 assert max(residual)<1e-6,residual
 return max(residual),changes
def runone(name):
 key,hold=name.split('-')
 f=fixture(key,hold)
 folder=parts/name
 result=json.loads((folder/'result.json').read_text())
 base=get(folder,'base')
 records=[]
 for i,entry in enumerate([result['before']]+result['entries']):
  pose=get(folder,'after'+str(i)) if i else base
  computed=panel(f,pose)
  assert computed==entry['panel'],(i,computed,entry['panel'])
  assert 'Saving' not in entry['bar']
  assert len(base['constraints'])==len(pose['constraints'])
  assert base.get('part_curves')==pose.get('part_curves')
  assert base.get('datums')==pose.get('datums')
  residual,changes=check(pose,base,f.want if key in ['W','H','D'] and hold in ['own','opposite','full'] else None)
  moved=[str(k) for k,v in coords(pose).items() if math.dist(v,coords(base)[k])>=1e-6]
  resized=[str(c['id']) for c,d in zip(pose['curves'],base['curves']) if abs(c.get('radius',0)-d.get('radius',0))>1e-6]
  val=computed[f.idx-1] if f.idx<=len(computed) else computed[0]
  hit=val==f.want
  sort='base' if i==0 else 'reached' if hit else 'silent' if entry['bar']=='Updated outline' else 'said'
  if hit and (key in ('PU','PV') and len(moved)>1 or f.circle and (len(moved)>1 or len(resized)>1) or key in ('W','H') and computed[:2]!=result['before']['panel'][:2]):sort='other'
  records.append(dict(cell=name,attempt=i,wanted=f.want,file=val,properties=entry['panel'][min(f.idx,len(computed))-1],sort=sort,bar=entry['bar'],panel=' / '.join(computed),moved=','.join(moved),resized=','.join(resized),drivers=','.join(changes),error=residual,pose='; '.join(pair(p) for p in coords(pose).values())))
 return records
def gridnames():return [k+'-'+h for k in keys for h in holds if k not in ('CU','CV','D') or h not in ('opposite','H','V')]
def writecsv(name,rows):
 with (root/name).open('w') as out:
  writer=csv.DictWriter(out,list(rows[0]))
  writer.writeheader()
  writer.writerows(rows)
if __name__=='__main__':
 rows=[]
 for name in gridnames():
  try:
   rows.extend(runone(name))
  except Exception as e:print('PROBLEM',name,repr(e))
 for i in range(1,4):
  subset=[r for r in rows if r['attempt']==i]
  print(i,collections.Counter(r['sort'] for r in subset))
  for category in ['other','silent','said']:print(category,' '.join(r['cell'] for r in subset if r['sort']==category))
 print('max residual',max(row['error'] for row in rows))
 writecsv('grid.csv',rows)
