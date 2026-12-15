from window import *
import json,math
S=Path(os.environ['S'])
def writefile(path):
    inode=path.stat().st_ino
    press('Save')
    until('saved new file contents',lambda u:path.stat().st_ino!=inode)
def opening():
    u=until('opening status',lambda u:'Opened part.solid' in u or 'failed)' in u)
    (home/'opening.txt').write_text(u)
    print(home.name,'opening',[x.strip() for x in u.splitlines() if 'Opened part.solid' in x])
    return u
def clickpoint(name,front=False):
    press('Select');press('Front' if front else 'Top');press('Fit')
    x,y,w,h=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',rc('ui','find','role=canvas')).groups())
    width=20 if name=='joined' else 30
    p=h*math.cos(math.radians(16))/(1.08*math.sqrt(width**2+500))
    delta=10 if front else width/2
    for event in ['move','click']:rc('mouse',f'k={event}',f'x={round(x+w/2+delta*p)}',f'y={round(y+h/2)}','wait=1')
    u=rc('ui');(home/'pick.txt').write_text(u)
    print('picked',summary(u))
    assert ('Selected: 1 face' if front else 'Selected: 1 edge') in u
def actY():
    lines=[l for l in rc('ui').splitlines() if 'text_field' in l]
    print('fields',[l.split(' focusable')[0] for l in lines])
    m=re.search(r'#([0-9a-f]+) text_field ="0"',lines[-6])
    assert m,lines
    assert 'handled:' in rc('ui','type',f'node={m[1]}','t=10','from=0','to=1')
    rc('key','c=ReturnKey','wait=1')
def geo(u):
    return re.search(r'volume ([-\d.]+) mm3',u)[1],re.search(r'mm2, centre \((.*?)\)',u)[1]
def seed(name):return S/(name+'filletseed.solid')
def reader(source,label,tool,old=False):
    with launch(source,label,old) as (r,b,w,t,folder,target):
        global rc,press,until,settled,home,path
        rc,press,until,settled,home,path=r,b,w,t,folder,target
        u=opening()
        data=settled(tool+' 1')
        rc('grab','out='+str(home/'reopen.png'))
        writefile(path)
        equal=path.read_bytes()==source.read_bytes()
        print(label,'equal',equal,'geometry',geo(data),'warning','uses its stored point' in u)
        return equal,geo(data),u
def replay(name,tool,label,tag=False):
    global rc,press,until,settled,home,path
    b='Mirror 1' if name=='mirror' else 'Linear Pattern 1'
    with launch(seed(name),label,tag) as (rc,press,until,settled,home,path):
        settled(b)
        clickpoint(name,tool=='Hole')
        press(tool)
        initial=settled(tool+' 1')
        if not tag:
            press(b)
            actY()
            changed=settled(tool+' 1')
            rc('grab','out='+str(home/'live.png'))
        writefile(path)
        a=json.loads(path.read_bytes())['items']
        print('saved',label,a[-2]['position'],a[-1].get('pick_names'),a[-1][tool.lower()])
        if not tag:assert a[-2]['position']==[0,10,0]
        source=path
    eq,g,msg=reader(source,label+'open',tool)
    if not tag:
        print('REPLAY',label,geo(initial),geo(changed),g,eq)
        assert eq and 'uses its stored point' not in msg and g==geo(changed) and float(g[1].split(',')[1])<10 and float(g[1].split(',')[1])>9
    else:reader(source,label+'tagopen',tool,True)
if __name__=='__main__':
 for arg in sys.argv[1:]:
    name,tool,label=arg.split('-')
    replay(name,tool,label,label.startswith('tag'))
