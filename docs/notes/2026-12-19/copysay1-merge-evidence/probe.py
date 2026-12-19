from window import *
import math,json,traceback,copy
def data(src):return json.loads(src.read_bytes())
def make(label,d):
 a=E/(label+'.solid');a.write_text(json.dumps(d));return a
class W:
 def __init__(s,r,h,p):
  s.rc,s.home,s.path=r,h,p
  s.label=h.name
  s.wait('opened',lambda:'Could not open' in s.all or 'Opened part' in s.all or 'Objects' in s.all)
  s.stable();s.show('open')
 def read(s):
  s.n=json.loads(s.rc('ui'))['trees'][0]['nodes']
  s.names=[n['name'] for n in s.n if n['role']=='button']
  s.txt=[n['name'] for n in s.n if n['role']=='static_text' and n['bounds'][2]>0]
  s.all='\n'.join(s.names+s.txt)
 def wait(s,label,ok):
  end=time.monotonic()+T
  while time.monotonic()<end:
   s.read()
   if ok():return
  s.show('timeout',True);raise ValueError('waiting for '+label)
 def stable(s):s.wait('build',lambda:not re.search(r'checking exact geometry|\(checking\)|updating\.\.\.|building exact|Building Chamfer|Building Hole|Building Fillet',s.all,re.I))
 def show(s,m,full=False,grab=False):
  s.read();(s.home/(m+'.json')).write_text(json.dumps(s.n,indent=1))
  print(s.label,m,[(n['path'].split('.')[-1],n['name'] or n['value']) for n in s.n if n['path'].endswith(('.status','.selection_note','.measure','.build_state')) or n['role']=='button' and 'object_list' in n['path'] and n['name'] or n['value'] and 'property_scroll' in n['path']])
  if grab:s.rc('grab','out='+str(s.home/(m+'.png')))
 def press(s,*buttons):
  for b in buttons:
   assert b not in ['Open','Import STEP','Save As','Export STL','Export STEP']
   s.read()
   n=next((n for n in s.n if n['role']=='button' and (n['name']==b or n['name'].startswith(b+' ('))),None)
   if not n:raise ValueError((b,s.names))
   a=s.rc('ui','act','node='+n['id'],'press','wait=1')
   if 'handled:' not in a:raise ValueError((b,a))
 def focus(s,b,m='body'):
  s.stable();s.press(b);s.stable();s.read()
  if any('Checking the input' in v for v in s.txt):s.press(b);s.stable()
  s.show(m)
 def view(s,v,dist):
  s.press('Select',v,'Fit');s.dist=dist
 def hit(s,a,b,hover=None):
  s.read();x,y,w,h=next(n['bounds'] for n in s.n if n['role']=='canvas')
  c=h*math.cos(math.radians(16))/(1.08*s.dist)
  s.xy(x+w/2+a*c,y+h/2-b*c,hover)
 def xy(s,x,y,hover=None):
  for action in ['move','click']:
   s.rc('mouse','k='+action,f'x={round(x)}',f'y={round(y)}','wait=1')
   if action=='move' and hover:s.show(hover)
 def key(s,k):s.rc('key','c='+k,'wait=1')
 def write(s,m):
  ino=s.path.stat().st_ino;s.press('Save');s.wait('save',lambda:s.path.stat().st_ino!=ino)
  z=s.home/(m+'.solid');z.write_bytes(s.path.read_bytes())
  print(s.label,m,'saved bytes',z.stat().st_size,[p.get('description') if p else None for p in data(z)['items'][-1].get('pick_names',[])])
  return z
 def field(s,id,v):
  s.read();n=next(n for n in s.n if n['id']==id)
  s.rc('ui','type','node='+id,'t='+v,'from=0','to='+str(len(n['value'])),'wait=1')
  s.read();assert next(n['value'] for n in s.n if n['id']==id)==v
  s.key('ReturnKey');s.stable()
 def cham(s):
  s.press('Chamfer');s.stable();s.show('made')
  if any(b.startswith('Chamfer 1') for b in s.names):
   s.focus('Chamfer 1','props')
   s.press('Undo');s.stable();s.show('undo');s.press('Redo');s.stable();s.show('redo')
   s.focus('Chamfer 1','redone');return s.write('first')
@contextlib.contextmanager
def win(src,label,tag=False):
 with launch(src,label,tag) as q:yield W(*q)
