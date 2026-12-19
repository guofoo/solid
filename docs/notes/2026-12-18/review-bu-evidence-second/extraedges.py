from bar import *
def load(n):return json.load(open(p/'parts'/(n+'.solid')))
def save(n,a):(p/'parts'/(n+'.solid')).write_text(json.dumps(a))
def hit(d):
 for name in ['Front','Fit']:d['click'](d['button'](name))
 x,y,w,h=next(n['bounds'] for n in d['nodes']() if n['path'].endswith('.viewport') or n['path']=='viewport')
 d['rc']('click','x='+str(x+w/2),'y='+str(y+h/2),'wait=1');print({k:v for k,v in d['fields']().items() if k in ['status','hint','selection_note','measure']},flush=True)
for side in ['h','b']:visit(side,'a','LittleOrigin',1320,'edge',hit)
for w in [760,1320]:
 for side in ['h','b']:visit(side,'a','ZDigits10000000',w,'zz')
for i,r in enumerate([1e-7,1e-6,1e-5,.0001,.0005,.001]):
 a=load('Slit')
 for b in a['items'][:2]:
  size=b['shape'];size['height']*=10;size['depth']*=10
 a['items'][1]['position'][0]=r
 n='Slice'+str(i);save(n,a)
 for side in ['h','b']:visit(side,'a',n,1320,'slice')
