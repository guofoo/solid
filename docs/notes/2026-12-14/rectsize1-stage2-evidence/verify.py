from grid import *
def enter_size(v):
 line=remote('ui','find','path=sketch_size','state=visible')
 node=re.search('#([a-f0-9]+) text_field',line)[1]
 assert remote('ui','type','node='+node,'t='+v,'from=0','to=0').startswith('handled:')
 keypress('ReturnKey')
def pose(s):
 return [p['at'] for p in s['points']]
def attempt(f,name,doc,value,expected):
 with window(name,doc,doc!=None):
  if doc is None:
   press('Sketch Top')
   press('Rectangle')
   click(650,450)
   remote('mouse','k=move','x=782','y=384','wait=1')
   enter_size('40 x 20')
   press('Pick')
   click(*((782,416) if f.vertical else (705,450)))
   ui=snapshot('pick')
  else:ui=select(f)
  print(name,'start',values(ui),flush=True)
  original=save('before')
  if name=='refused':
   typefield(remote('ui'),4,'30')
   assert values(snapshot('prepared'))==['20','15','40','30']
  base=save('base')
  frame('before')
  readings=[]
  for i in range(1,4):
   typefield(remote('ui'),f.idx,value)
   ui=snapshot('after'+str(i))
   bar=status()
   if i==1:frame('after')
   saved=save('after'+str(i))
   print(name,i,values(ui),bar,pose(saved),flush=True)
   assert values(ui)==expected
   for key in ('constraints','datums','next_ids','outlines'):
    assert saved.get(key)==base.get(key),key
   if f.key=='W':
    assert pose(saved)[:4]==[[0,0],[60,0],[60,20],[0,20]]
    if i==1:assert 'centre moved to (30, 10)' in bar and 'Origin' in bar
   elif f.key=='D':
    assert saved['curves'][0]['radius']==15 and pose(saved)==[[15,10],[0,10]]
    if i==1:assert 'centre moved to (15, 10)' in bar and 'Point on' in bar
   else:
    assert saved==base
    assert 'stays' in bar and 'Origin' in bar and 'Updated outline' not in bar
    if doc is None:assert 'Length 1 = 40 mm' in bar and 'Length 2 = 20 mm' in bar
   readings.append([values(ui),bar,pose(saved)])
  press('Undo')
  snapshot('undo')
  receipt=status()
  frame('undo')
  undo=save('undo')
  print(name,'Undo',receipt,pose(undo),flush=True)
  if doc is None:
   assert not undo['curves'] and not undo['constraints'] and not undo['points']
  else:
   assert undo==original
  (parts/name/'readings.json').write_text(json.dumps(dict(readings=readings,undo=receipt),indent=2))
  print('PASS',name,flush=True)
def check(name):
 if name in ['width','saved50']:
  f=fixture('W','origin')
  doc=readpart('now-w-after-60')
  if name=='width':
   for p in doc['items'][0]['sketch']['points']:
    if p['id'] in (2,3):p['at'][0]=40.
  else:f.bounds=[0,0,50,20,0]
  attempt(f,name,doc,'60',['30','10','60','20'])
 elif name in ('RU','RV'):
  f=fixture(name,'full')
  attempt(f,'loss-'+name,None,'30' if f.vertical else '60',['20','10','40','20'])
 elif name=='rim':
  f=fixture('D','rim')
  attempt(f,name,f.doc,'30',['15','10','30'])
 elif name=='refused':
  f=fixture('RU','origin')
  attempt(f,name,f.doc,'30',['20','15','40','30'])
 else:raise ValueError(name)
fail=[]
for case in sys.argv[1:] or ['width','saved50','RU','RV','rim','refused']:
 try:check(case)
 except Exception:
  print('FAIL',case,traceback.format_exc(),flush=True)
  fail.append(case)
assert not fail,fail
