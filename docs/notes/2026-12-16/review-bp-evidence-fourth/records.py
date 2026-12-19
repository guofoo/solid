from extra import *
base=Path(os.environ['THIRD'])
def fixture(k):
 key='drawings/Chamfer-gone'
 if k in ('plane','part','sketch','plane-stale'):key='drawings/Plane-gone'
 if k in ('badowner','badowner-name','badowner-names','noowner','empty','ownerdupe','owners-str','endname'):key='hit-head-ok-in'
 if k=='end': key='drawings/end-after'
 if k=='inside':key='drawings/Direction-gone'
 if k in ('pair','pairbad'):key='side-double/saved'
 if k in ('staleplane','stalesketch'): key='drawings/'+('Plane' if k=='staleplane' else 'Sketch')+'-extra-out'
 if k=='mixed3': key='more-triple/saved'
 d=data(base/(key+'.solid'))
 i=next(i for i in reversed(d['items']) if i.get('pick_names'))
 p=i['pick_names'][0]; r=p['removed_repeats'];f=r[0]
 if k in ('plane','part','sketch'):
  target={'plane':4,'part':6,'sketch':1}[k]
  item=next(q for q in d['items'] if q['id']==target)
  owner=[target,item['name']]
  p['removed_owners'].append(owner); r.insert(0,owner+['mirror'])
 if k=='plane-stale':
  r[0][2]='not-a-kind'
 if k=='noowner':del p['removed_owners']
 if k=='badowner':p['removed_owners'][0].pop()
 if k=='badowner-name':p['removed_owners'][0][1]=False
 if k=='badowner-names':p['removed_owners'].append([99])
 if k=='owners-str':p['removed_owners']='wrong'
 if k=='ownerdupe':p['removed_owners'].append([4,'Locating lugs'])
 if k=='empty':r.clear()
 if k in ('shortfirst','shortlast','longfirst','longlast','badfirst','badlast','stringid','repeat3','fraction','badshape','floatid'):
  p['description']='obsolete marker'
  other=f.copy()
  if k.startswith('short'):other.pop()
  if k.startswith('long'):other.append(2)
  if k.startswith('bad'):other[2]='unknown'
  if k=='floatid':other[0]=3.0
  if k=='fraction':other[0]=3.9
  if k=='stringid':other[0]='3'
  if k=='repeat3':r.append(other)
  if k=='badshape':other={'id':3}
  r.insert(0 if 'first' in k else 1,other)
 if k in ('pair','pairbad'):
  i['chamfer']['edges'].append([-12.,20.,16.]);b=copy.deepcopy(p);i['pick_names'].append(b)
  b['faces'][1]['parents'].pop()
  b['description']=b['description'].replace(', the copy of Mirror 1 (removed)','')
  b['removed_owners'].pop();b['removed_repeats'].pop()
  if k=='pairbad':b['removed_repeats'][0][2]='spiral'
 if k=='mixed3':
  r.extend([r[1].copy(),[99,'Bogus','mirror']])
  r[2][2]='spiral'
 if k=='endname':
  r.clear();p['removed_owners'][0][1]='lugs';p['description']='edge at Box 1 top / Hole 1 at Point 4, copy 3 of Westlugs (removed) wall'
 return d,i['name']
def probe(k,control):
 d,name=fixture(k)
 lab=('base-' if control=='without' else control+'-')+'rec-'+k
 if control=='without':
  for i in d['items']:
   for p in i.get('pick_names',[]):
    if p:p.pop('removed_repeats',None)
 src=make(lab+'-input',d)
 tree={'main':True,'tag':'tag'}.get(control,False)
 with win(src,lab,tree) as w:
  if 'Could not open' in w.all:return
  w.focus(name,'check');z=w.write('saved')
  print('KEYS',lab,[(p.get('removed_owners'),p.get('removed_repeats')) if p else None for i in data(z)['items'] if i['name']==name for p in i.get('pick_names',[])])
 checkback(z,lab,name,tree)
if __name__=='__main__':
 for k in sys.argv[2:]:
  for control in sys.argv[1].split(','):
   try:probe(k,control)
   except Exception:traceback.print_exc()
