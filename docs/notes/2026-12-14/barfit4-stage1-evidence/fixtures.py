from driver import *
from copy import deepcopy
n=Path(os.environ['NOTES'])
hand=n/'by-hand-16-parts'
def read(name):return json.loads((hand/(name+'.solid.unchecked')).read_text())
def save(d,name):
 d=deepcopy(d);d['next_id']=max(i['id'] for i in d['items'])+1
 (parts/(name+'.solid')).write_text(json.dumps(d))
stack=json.loads((n/'review-bj-evidence/stack.solid.unchecked').read_text())
stock=read('a-done'); stock['items']=stock['items'][:7]
def pattern(k):
 a=deepcopy(stock);a['items'][6]['pattern'].update(spacing=50.,count=k)
 return a
def fail(d,k):
 for j in range(k):
  base,tool=deepcopy(stack['items'][3+j*2:5+j*2])
  a=20+j*2
  base['id']=a;tool['id']=a+1;tool['fillet']['source']=a
  if k==2 and j==1:
   tool['chamfer']=tool.pop('fillet');tool['name']='Chamfer 3';tool['chamfer']['size']=tool['chamfer'].pop('radius')
  d['items'] += [base,tool]
 return d
def simple():return dict(stack,items=deepcopy(stack['items'][:1]))
def sketch(d,kind):
 s=deepcopy(json.loads(next(hand.glob('a-very*')).read_text())['items'][11]);s['id']=40;s['name']='Sketch 6'
 if kind!='mixed':
  sk=s['sketch'];sk['points']=sk['points'][:1];sk['curves']=sk['curves'][:1];sk['points'][0]['at']=[14.,24.]
  if kind=='full':
   sk['constraints']=[dict(id=1,type='fix',point=1),dict(id=2,type='radius',curve=1,value=3.)];sk['next_ids'][2]=3
 d['version']=41;d['items'].append(s)
 return d
if __name__=='__main__':
 for k in (3,6,8,12,14,50,52):save(pattern(k),'P'+str(k))
 for j in (1,2,3):
  save(fail(simple(),j),['','F','FC','FFF'][j])
  if j<3:
   for k in (3,6):save(fail(pattern(k),j),'P'+str(k)+['','F','FC'][j])
 save(stack,'stack')
 save(simple(),'none')
 for f in ['c1','m1','m2','m3','m4','f6-order1','s11']:save(read(f),f)
 a=read('s11');a['items'].pop();save(a,'lug')
 save(dict(stack,items=stack['items'][:3]),'branch')
 rev=Path('docs/notes/2026-12-03/by-hand-7/bracket.solid').read_text().replace('"extrude": {"sketch": 1, "height": 100.0,','"extrude": {"sketch": 1, "height": -100.0,',1)
 (parts/'reverse.solid').write_text(rev)
 for kind in ('full','under','mixed'):
  for tag,base in [('plain',simple()),('receipt',simple()),('one',pattern(3)),('three',fail(simple(),3)),('late',pattern(6))]:
   save(sketch(base,kind),tag+kind)
