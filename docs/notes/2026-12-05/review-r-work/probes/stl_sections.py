"""Independent intersections of axis-parallel lines with exported triangles."""
from design import *
import struct
def triangles(p):
    raw=p.read_bytes();n=struct.unpack_from('<I',raw,80)[0];assert len(raw)==84+50*n
    return [[t[3:6],t[6:9],t[9:12]] for t in struct.iter_unpack('<12fH',raw[84:])]
def sections(tris,axis,coords):
    u,v=([q for q in range(3) if q!=axis]);s,t=coords;hits=[]
    for a,b,c in tris:
        bx,by=b[u]-a[u],b[v]-a[v];cx,cy=c[u]-a[u],c[v]-a[v]
        det=bx*cy-by*cx
        if abs(det)<1e-12:continue
        x=(s-a[u])*cy-(t-a[v])*cx;y=bx*(t-a[v])-by*(s-a[u]);x/=det;y/=det
        if min(x,y,1-x-y)<-1e-8:continue
        hits.append(a[axis]+x*(b[axis]-a[axis])+y*(c[axis]-a[axis]))
    unique=[]
    for h in sorted(hits):
        if not unique or abs(unique[-1]-h)>1e-4:unique.append(h)
    return unique
def signed_volume(tris):
    def det(a,b,c):
        return a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0])
    return abs(sum(det(a,b,c) for a,b,c in tris)/6)
def samples(t):
    if t=='bushing':
        return [(1,xy,w) for xy,w in [((-24.03,.04),[]),((.03,-24.04),[]),((.03,24.04),[]),((24.03,.04),[]),((.03,.04),[]),((-20,.04),[0,6]),((17,.04),[0,12,16,24])]]
    if t=='block':
        return [(1,xy,w) for xy,w in [((-30.03,15.02),[0,32]),((-12.03,15.02),[0,32]),((6.03,15.02),[0,29]),((24.03,15.02),[0,32]),((16.03,13.02),[0,40])]]+[(0,(20.02,.03),[]),(2,(.03,20.02),[])]
    if t=='lever':
        return [(1,xy,w) for xy,w in [((-25.03,.04),[]),((25.03,.04),[]),((-29.03,.04),[0,14]),((29.03,.04),[0,14]),((.03,.04),[0,6]),((.03,11.5),[0,4+sqrt(4-1.5**2)])]]
    if t=='seat-command':
        return [(1,xy,w) for xy,w in [((.03,.03),[-5,-1]),((14.03,.03),[-5,-1]),((28.03,.03),[-5,5]),((29.9,1.),[-5,5])]]
def run(t):
    p=WORK/(t+'.solid');env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(OUT/'data'),SOLID_LOCK_DIR=str(OUT/'locks'))
    raw=WORK/(t+'-native.stl')
    for a in ([APP,'--export-stl',raw,p],):
        r=subprocess.run(a,timeout=HANG,env=env,capture_output=True,text=True);print('CLI',t,r.returncode,r.stdout,r.stderr);r.check_returncode()
    for p in (raw,WORK/(t+'-from-step.stl')):
        tris=triangles(p);print('SECTION',t,p.name,len(tris),signed_volume(tris))
        for axis,coord,want in samples(t):
            vox=sections(tris,axis,coord);good=len(want)==len(vox) and all(abs(a-b)<.04 for a,b in zip(want,vox));print('PASS' if good else 'MISS',p.name,axis,coord,vox,want)
if __name__=='__main__':
    for t in sys.argv[1:]:wrap(run,t)

