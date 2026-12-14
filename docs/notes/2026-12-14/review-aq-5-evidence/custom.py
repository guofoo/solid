exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
parts5=r/'parts'
parts5.mkdir(exist_ok=True)
def put(k,d):
 f=parts5/(k+'.solid');f.write_text(json.dumps(d,indent=2));return f
def build(k,src):
 d=json.loads(src.read_text());g=d['items'][1]['sketch'];c=g['constraints']
 if k=='dualhold':
  c[3]={'id':4,'type':'point_on','point':5,'curve':10}
 if k=='dualrelax':
  c[3]={'id':4,'type':'point_on','point':5,'curve':10}
  c[9]={'id':10,'type':'equal','a':4,'b':6}
 if k=='dualseed':
  d['items'][0]['shape']['width']=50
  for p0 in g['points']:
   if p0['at'][0]==20:p0['at'][0]=25
   elif p0['at'][0]==-20:p0['at'][0]=-25
   else:p0['at'][0]=15
 if k=='dualthick':
  c[-1]['value']=1.
  for p0 in g['points']:
   if p0['id'] in [7,8]:p0['at'][1]=-7.
 if k.startswith('collapse'):
  g['points']=g['points'][:4]+[dict(id=j+3,at=list(t)) for j,t in enumerate([(-10.,-6.),(0.,-6.),(15.,-6.),(15.,-1.),(-10.,-1.)])]
  g['curves']=g['curves'][:2]+[dict(id=j+2,number=j+2,type='line',a=j+3,b=(j+1)%5+3) for j in range(5)]
  g['outlines'][0]['curves']=[2,3,4,5,6]
  c=[dict(type='fix',point=i) for i in [3,4,7]]+[dict(type='horizontal',curve=i) for i in [3,5]]+[dict(type='vertical',curve=4),dict(type='distance_to_line',point=6,curve=10,value=5.,number=1)]
  if k=='collapse2':c[-1]['point']=5
  if k=='collapse3':c[-2]=dict(type='distance_to_line',point=5,curve=10,value=5.,number=2)
  g['constraints']=[dict(id=i+1,**x) for i,x in enumerate(c)]
 if k=='ownstep':
  for p0 in g['points']:
   if p0['id'] in (6,7):p0['at'][0]=13.
   if p0['id'] in (7,8,9,10):p0['at'][1]+=3e-10
  c[11]['value']=7.;c[12]['value']=8e-10;c[13]['value']=13.
 return put(k,d)
def test(k,f,p,width):
 with ArcWindow(p,'follow-'+k,f) as v:
  t=ready(v);print('OPEN',p,k,bar(t),treerows(t),flush=True)
  if 'Box 1' not in treerows(t):return
  t=steps(v,['Box 1',('field',1,width)])
  print('WIDTH',p,k,width,bar(t),treerows(t),flush=True)
  result(v);save(v)
  step(v,newpick(ready(v),'Sketch 1'),'sk')
  print('PANEL',p,k,[l.split('"')[1] for l in v.ui().splitlines() if 'static_text "' in l and '1263,' in l][:7],flush=True)
if __name__=='__main__':
 for k in sys.argv[1:]:
  name=k.split('-')[0]
  f=build(name,a/('b6/two-edges.solid' if name.startswith('dual') else 'b6/distance-to-edge.solid'))
  for p in ['old','new']:
   test(k,f,p,k.split('-')[1] if '-' in k else '50')
