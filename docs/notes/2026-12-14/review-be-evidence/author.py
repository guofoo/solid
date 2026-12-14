from window import *
import json,math
tag=sys.argv[1]
tool=sys.argv[2]
a=json.loads((E/'legacy.solid').read_text())
a['items'].pop()
(E/'block.solid').write_text(json.dumps(a))
def field(k,v):
 node=rc('ui','find','role=text_field',f'nth={k}')
 m=re.search(r'#([0-9a-f]+) text_field ="([^"]*)"',node)
 assert m,node
 assert 'handled:' in rc('ui','type',f'node={m[1]}',f't={v}','from=0',f'to={len(m[2])}')
 rc('key','c=ReturnKey','wait=1')
def snap(n):
 u=rc('ui');(home/(n+'.txt')).write_text(u)
 print(n,summary(u),[s.split(' focusable')[0] for s in u.splitlines() if 'text_field' in s][:9])
 return u
with launch(E/'block.solid',tag) as (rc,press,until,settled,home,path):
 settled('Loft 1')
 press('Select');press('Top');press('Fit')
 x,y,w,h=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',rc('ui','find','role=canvas')).groups())
 p=h*math.cos(math.radians(16))/(1.08*math.sqrt(600))
 for event in ['move','click']:rc('mouse',f'k={event}',f'x={round(x+w/2+5*p)}',f'y={round(y+h/2)}','wait=1')
 assert 'Selected: 1 edge' in snap('picked')
 press(tool)
 settled(tool+' 1');snap('initial')
 press('Loft 1');u=snap('loft')
 if len(sys.argv)>3:
  field(int(sys.argv[3]),10)
  snap('typed')
  settled(tool+' 1')
  snap('built')
  rc('grab','out='+str(home/'built.png'))
  press('Save')
  until('file saved',lambda u:'Saved' in u)
  print(json.loads(path.read_text())['items'][-2:])
if len(sys.argv)>3:
 with launch(path,tag+'open') as (rc,press,until,settled,home,path):
  snap('opening')
  settled(tool+' 1');snap('built')
  rc('grab','out='+str(home/'built.png'))
