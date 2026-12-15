from window import *
import math,json
S=E.parent/'second'
p=json.loads((S/'patternfilletseed.solid').read_text())
grid=json.loads((E/'finish-grid.solid').read_text())['items'][-2]['pattern']
p['items'][-1]['pattern']=grid
p['version']=34
a=E/'grid.solid'
a.write_text(json.dumps(p))
if len(sys.argv)==1:
 with launch(E/'finish-grid.solid','gridFinish') as (rc,press,until,settled,home,path):
    settled('Chamfer 1')
    rc('grab','out='+str(home/'props.png'))
for case in sys.argv[1:] or ['Trial','Main','Tag']:
 with launch(a,'grid2'+case,{'Main':'main','Tag':True}.get(case,False)) as (rc,press,until,settled,home,path):
    settled('Linear Pattern 1')
    press('Select');press('Front');press('Fit')
    x,y,w,h=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',rc('ui','find','role=canvas')).groups())
    sc=h*math.cos(math.radians(16))/(1.08*math.sqrt(40**2+34**2+20**2))
    for target,xp in [('cap',15),('edge',20)]:
        for event in ['move','click']:rc('mouse',f'k={event}',f'x={round(x+w/2+xp*sc)}',f'y={round(y+h/2-12*sc)}','wait=1')
        u=rc('ui');(home/(target+'.txt')).write_text(u)
        print(case,target,[s.strip() for s in u.splitlines() if ('Selected' in s or 'copy ' in s or 'column' in s) and 'static_text' in s])
        rc('grab','out='+str(home/(target+'.png')))
    if 'Selected: 1 edge' in u:
        press('Chamfer')
        settled('Chamfer 1')
        st=path.stat().st_ino
        press('Save');until('new file',lambda u:path.stat().st_ino!=st)
        print('saved',case,json.loads(path.read_bytes())['items'][-1].get('pick_names'))
