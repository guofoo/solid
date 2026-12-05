from stl_sections import *
from math import cos,sin,radians,log2,floor
def invert(point,t,r):
    x,y,z=[a-b for a,b in zip(point,t)]
    ax,ay,az=map(radians,r)
    x,y=x*cos(az)+y*sin(az),-x*sin(az)+y*cos(az)
    x,z=x*cos(ay)-z*sin(ay),x*sin(ay)+z*cos(ay)
    y,z=y*cos(ax)+z*sin(ax),-y*sin(ax)+z*cos(ax)
    return (x,y,z)
def run(p):
    t=p.stem;item=json.loads((WORK/(t+'.solid')).read_text())['items'][-1];kind=t.split('-')[1]
    env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(OUT/'data'),SOLID_LOCK_DIR=str(OUT/'locks'))
    f=WORK/(t+'-placement.stl');resp=subprocess.run([APP,'--export-stl',f,p],env=env,timeout=HANG,capture_output=True,text=True);print('STL',t,resp.returncode,resp.stdout.strip(),resp.stderr.strip())
    if resp.returncode:return
    tri=[tuple(invert(v,item['position'],item['rotation']) for v in face) for face in triangles(f)]
    # An f32 export at x=1,000,000 mm has 0.0625 mm resolution; this is in addition to chord error.
    largest=max(1,max(abs(v) for v in item['position']));ulp=2**(floor(log2(largest))-23);lim=.042+2*ulp
    for axis,coord,want in samples(kind):
        got=sections(tri,axis,coord);ok=len(got)==len(want) and all(abs(a-b)<lim for a,b in zip(got,want))
        print('WORLD RAY',t,axis,coord,'read',got,'expected',want,'bound',lim,'pass',ok)
if __name__=='__main__':
    for f in sorted(WORK.glob('frame-*.step')):wrap(run,f)

