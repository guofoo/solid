import os,sys,json
from pathlib import Path
root=Path(os.environ['PROBE'])
review=Path(os.environ['BU'])
p=root/sys.argv[1]
(p/'parts').mkdir(parents=True,exist_ok=False)
os.environ['SECOND']=str(p)
steps=(review/'window.py').read_text().split("if __name__")[0].replace("if name in ['Failch'","if name in ['Between','Three','LocalNarrowWall-1-3','W-5-2-9','Pattern','Failch'")
exec(steps)
def part(name):
 if name=='Three':
  d=json.loads((review/'parts/Between.solid').read_text())
  x=json.loads(json.dumps(d['items'][4]));x.update(id=8,name='Chamfer 2')
  x['chamfer'].update(source=7,size=80.,edges=[[0.,24.,-6.]])
  d['items'].append(x);d['next_id']=9
  return json.dumps(d).encode()
 if name=='Pattern':return (root/'floor/Copies-3-0.01-0.0005.solid').read_bytes()
 return (review/'parts'/(name+'.solid')).read_bytes()
def act(d):
 def button(label):d['click'](d['wait'](lambda:d['button'](label),label))
 def output(k):
  text=d['fields']()
  print(d['tag'],k,{a:b for a,b in text.items() if a in ['measure','status','mass_note','selection_note','hint','build_state']},flush=True)
  (d['folder']/(k+'.json')).write_bytes((d['folder']/'last.json').read_bytes())
 name=d['name']
 if name=='LittleOrigin':
  button('Front');button('Fit')
  x,y,w,h=next(n['bounds'] for n in d['nodes']() if n['path'].split('.')[-1]=='viewport')
  d['rc']('click','x='+str(x+w/2),'y='+str(y+h/2),'wait=1');output('edge')
 elif name in ['Between','Three']:
  for j,row in enumerate((['Fillet 1']+(['Chamfer 2'] if name=='Three' else [])+['Chamfer 1'])*2):
   button(row);d['wait'](lambda:('5760' if row=='Chamfer 1' else '5458') in d['reading']().get('measure',''),row);output(str(j))
 else:
  if name in ['LocalNarrowWall-1-3','W-5-2-9','Pattern']:
   d['wait'](lambda:'mm3' in d['reading']().get('measure',''),'stock volume')
  output('panel')
  if name in ['round-1-lin40','ZDigits10000000']:d['rc']('grab','out='+str(d['folder']/'panel.png'))
for mode in ['a','m']:
 for name in ['LocalNarrowWall-1-3','W-5-2-9','Pattern','Oblique','Slit','Slice4','LittleOrigin','round-1-lin40','ZDigits10000000','Between','Three']:
  if len(sys.argv)>2 and name not in sys.argv[2:]:continue
  data=part(name);(p/'parts'/(name+'.solid')).write_bytes(data)
  for width in ([483,760,1320] if name in ['round-1-lin40','ZDigits10000000','Between','Three'] else [1320]):
   if name in ['Between','Three']:os.environ['ROW']='Chamfer 1'
   else:os.environ.pop('ROW',None)
   os.environ['TEST_SIZE']=str(width)+'x1050@1'
   tag=f'h:{mode}:{name}@{width}'
   go(tag,act)
   assert (p/'ui'/tag.replace(':','_')/'part.solid').read_bytes()==data
