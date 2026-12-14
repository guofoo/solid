exec((__import__('pathlib').Path(__file__).parent/'base.py').read_text())
def rows(t):
 return [a.split('"')[1] for a in t.splitlines() if ' button "' in a and re.search(r' \d?\d,\d{3} ',a) and 'offscreen' not in a]
def info(t):
 return [a.split('"')[1] for a in t.splitlines() if 'static_text "' in a and any(s in a for s in ('mm3','approximate:','failed','checking exact','different corner','overlap','cannot'))]
def ready(v):
 return v.wait(lambda t:not re.match(r'(Building|Checking|Solving|Making|Computing|Finding|Preparing|Creating|Resolving|Loading)\b',bar(t)) and 'checking exact geometry' not in t and '11,949 ' in t, 'answer and final worker')
def step(v,cmd,i=0):
 if isinstance(cmd,tuple):
  if cmd[0]=='field':v.field(*cmd[1:])
  elif cmd[0]=='pix':v.click(*cmd[1:])
  elif cmd[0]=='snap':v.frame(cmd[1])
  elif cmd[0]=='shift':
   m=re.search(r' (\d+),(\d+) (\d+)x(\d+)',v.rc('ui','find',f'q=role=button name="{cmd[1]}"'))
   assert m
   x,y,a,b=map(int,m.groups());v.click(x+a/2,y+b/2,True)
  else:v.pos(*cmd)
 elif cmd.startswith('#'):v.field(0,cmd[1:])
 elif cmd.startswith(':'):key(v,cmd[1:])
 elif cmd=='save':save(v,str(i))
 else:v.press(cmd)
 t=ready(v)
 (v.dir/f'a{i}.txt').write_text(t)
 print(i,cmd,bar(t)[:215],info(t)[:3],flush=True)
 return t
def steps(v,ops,prefix=''):
 for i,cmd in enumerate(ops):t=step(v,cmd,str(prefix)+str(i))
 return t
def recheck(p,label,f,what):
 with ArcWindow(p,label,f) as v:
  t=ready(v);look(v,'open')
  print('ROWS',rows(t))
  if what and 'button "'+what+'"' in t:step(v,what)
  t=ready(v);look(v,'final')
  print('RESULT',v.dir.name,rows(t),info(t),bar(t)[:200],flush=True)
  save(v)
  print('BYTES',v.dir.name,f.read_bytes()==v.path.read_bytes(),flush=True)
def execute(label,ops,what=None,source=None,p='old',again=True):
 print('CASE',p,label,flush=True)
 with ArcWindow(p,'make-'+label,source) as v:
  t=steps(v,ops);print('ROWS',rows(t))
  if what and 'button "'+what+'"' in t:step(v,what,'selected')
  look(v,'result'); print('MADE',label,info(v.ui()),flush=True)
  save(v);f=v.path
  print('FILE',f,[(x['name'],list(x)[2],len(x.get('sketch',{}).get('outlines',[]))) for x in json.loads(f.read_text())['items']],flush=True)
 if again:
  for q in ['old','new']:recheck(q,'read-'+p+'-'+label,f,what)
 return f
def chain(seq=five,pt=(0,0)):return ['Line',pt]+['#'+x for x in seq]
front='Sketch Front';right='Sketch Right';fin='Finish Sketch';ex='Extrude';cut='Extrude Cut'
box=['Box','Front','Fit']
face=box+[('pix',716,495),'Sketch on Face']
circle=['Circle',(0,0),'#4']
both=['Sketch 1',('shift','Sketch 2')]
tiny=['10 0','0.0000000005 90','10 0','10 90','20 180','10.0000000005 270']
def choice(k):
 return {
 'slot':([front,'Slot',(0,0),(40,0),'#0.000000002',fin,ex],'Extrude 1'),
 'gap':([front,'Centre Rectangle',(0,0),'#30 20','Circle',(0,0),'#19.999999999',fin,ex],'Extrude 1'),
 'sweep':([right]+chain()+[fin,front,'Path',(0,0),(25,0),':ReturnKey',fin]+both+['Sweep'],'Sweep 1'),
 'path':([right]+circle+[fin,front]+chain(['10 0','0.0000000005 0','15 0'])+[':Escape',fin]+both+['Sweep'],'Sweep 1'),
 'loft':([front]+chain()+[fin,front]+circle+[fin,('field',3,'20')]+both+['Loft'],'Loft 1'),
 'turn':([front]+chain()+[fin,'Revolve'],'Revolve 1'),
 'cut':(box+[front]+chain()+[fin,cut],'Extrude Cut 1'),
 'face':(face+chain()+[fin,ex],'Extrude 1'),
 'pattern':([front]+chain()+[fin,ex,'Linear Pattern'],'Linear Pattern 1'),
 'mirror':([front]+chain()+[fin,ex,'Mirror'],'Mirror 1'),
 'straight':([front]+chain(tiny)+[fin,ex],'Extrude 1'),
 }[k]
if __name__=='__main__':
 for k in sys.argv[1:]:
  try:execute(k,*choice(k))
  except (AssertionError,IndexError) as e:print('STOP',k,str(e)[:240],flush=True)
