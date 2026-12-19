from bar import *
import copy
def load(n):return json.load(open(p/'parts'/(n+'.solid')))
def save(n,a):(p/'parts'/(n+'.solid')).write_text(json.dumps(a))
a=load('Nested');b=load('DoubleBad')['items'][-1];b['fillet']['source']=6;b['id']=7;a['next_id']=8;a['items'].append(b)
save('Between',a)
b=load('Both')['items'][-1];b['id']=8;a['items'].append(b);a['next_id']=9;save('TwoBetween',a)
a=load('Both');b=a['items'][-1];b['name']='Other block'
a['items'][3]['name']='Stock 456';x=copy.deepcopy(a['items'][4]);x['chamfer']['source']=6;x['chamfer']['edges']=[[45.,17.,6.]];x['name']='Chamfer 2';x['id']=7;a['next_id']=8;a['items'].append(x);save('BothBad',a)
a=load('round-1-lin40');a['items'][-1]['position']=[10000000.,0.,0.];save('LongDigits',a)
def select(d):
 for name in (['Other block','Chamfer 1'] if d['name']=='Both' else ['Chamfer 2','Chamfer 1'] if d['name']=='BothBad' else ['Fillet 1','Chamfer 1']):
  z=d['button'](name)
  if z:
   d['click'](z);print('other selection',name,d['reading'](),flush=True)
 panel(d)
for side in ['h','b']:
 for w in [483,1320]:
  os.environ['TEST_SIZE']=str(w)+'x1050@1'
  os.environ['ROW']='Chamfer 1'
  for name in ['Between','TwoBetween','BothBad','Both']:
   go(side+':a:'+name+'@'+str(w)+'_more',select)
  os.environ.pop('ROW')
  go(side+':a:LongDigits@'+str(w),panel)
for name in ['Pin','Slit','Hair','Oblique','LittleOrigin']:
 for side in ['h','b']:go(side+':m:'+name+'@three',panel)
