"""Analytic surface area and first moments of the three original parts, forwarded to world coordinates."""
from world_frames import *
from math import acos,cos
def properties(part):
    if part=='bushing':
        seg=900*acos(21/30)-21*sqrt(459)
        vf=6*pi*(900-36); vh=18*pi*(324-36); vg=4*pi*(324-225); vn=6*seg; vb=24*pi
        v=vf+vh-vg-vn-3*vb
        m=[-6*(2/3)*459**1.5+24*vb,3*vf+15*vh-14*vg-3*vn-9*vb,0.]
        area=pi*((900-36)+(900-324)+2*30*6+2*18*14+2*15*4+2*(324-225)+(324-36)+2*6*24)-2*seg-2*acos(21/30)*30*6+2*sqrt(459)*6+3*pi*(4*6-8)
    if part=='block':
        stock=192000-140*25*pi+16*125/3; pocket=1100; bore=32*pi; v=stock-pocket-3*bore
        m=[-6*pocket-(-30-12+24)*bore,20*stock-34.5*pocket-3*36*bore,-15*(pocket+3*bore)]
        area=2*(80*40+80*60+40*60)-4*25*pi+2*pi*5*140-16*25+4*10*11+3*2*pi*2*8
    if part=='lever':
        web=11520;boss=512*pi;bore=56*pi;corner=4-pi;v=web+2*(boss-bore)-160*corner
        # The round removes a 2x2 square less a quarter disc. That square spans y=4..6.
        qy=4+8/(3*pi);my=4*5-pi*qy
        m=[0.,3*web+2*(10*boss-7*bore)-160*my,0.]
        area=5088+256*pi+96*pi-164*(4-pi)
    return v,area,[i/v for i in m]
def move(c,t,r):
    x,y,z=c;ax,ay,az=map(radians,r)
    y,z=y*cos(ax)-z*sin(ax),y*sin(ax)+z*cos(ax)
    x,z=x*cos(ay)+z*sin(ay),-x*sin(ay)+z*cos(ay)
    x,y=x*cos(az)-y*sin(az),x*sin(az)+y*cos(az)
    return [i+j for i,j in zip((x,y,z),t)]
def read(path,tag,feat,p,kind):
    with opened(path,tag+'-'+kind+'-moments') as w:
        if kind=='step':
            w.until('imported STEP',lambda:'Imported' in (w.status() or '')); feat=w.buttons()[-1]
        show(w,feat)
        def done():
            t=w.ui()
            if any(v in t for v in ('(checking)','checking exact','rechecking')):return
            return re.search(r'(about |area )([0-9.]+) mm2, centre \(([-.0-9]+), ([-.0-9]+), ([-.0-9]+)\)',t)
        m=w.until('area and centre of '+feat,done); actual=[m[i] for i in range(2,6)]
        exp=[p[0],*p[1]];ds=[abs(float(a)-b) for a,b in zip(actual,exp)]
        units=[10**(-len(a.split('.')[1])) if '.' in a else 1 for a in actual]
        ok=all(d<s+1e-7 for d,s in zip(ds,units))
        print('MOMENT',tag,kind,'actual',actual,'desired',exp,'delta',ds,'within displayed units',ok,'approx',m[1].strip()=='about',flush=True)
        if not ok:snapframe(w,tag+'-'+kind+'-moments')
def run(f,part):
    item=json.loads(f.read_text())['items'][-1];v,a,c=properties(part)
    assert abs(v-truth[part])<1.e-5,(part,v,truth[part])
    pair=(a,move(c,item['position'],item['rotation']))
    read(f,f.stem,root[part],pair,'native')
    imp=WORK/(f.stem+'-step.solid')
    if not imp.is_file() and f.with_suffix('.step').is_file():shutil.copy(f.with_suffix('.step'),imp)
    if imp.is_file():read(imp,f.stem,root[part],pair,'step')
if __name__=='__main__':
    for part in ('lever','block','bushing'):wrap(run,WORK/(part+'.solid'),part)
    for f in sorted(WORK.glob('frame-*.solid')):
        if not f.stem.endswith('-step'):wrap(run,f,f.stem.split('-')[1])

