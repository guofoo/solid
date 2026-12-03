#!/bin/sh
# Build the enclosure from an empty document through the hidden GPU window.
# Check every feature, the file round trip and both manufacturing exports.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.21.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 -I - "$root" "$out" <<'PY'
import collections, contextlib, json, math, os, re, struct, subprocess, sys, time
from pathlib import Path

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root, out = (Path(p).resolve() for p in sys.argv[1:])
app, remote = (root/'target/release'/n for n in ('solid', 'solid-remote'))
items = []

def add(name, position=(0,0,0), visible=True, **kind):
    i = len(items)+1
    items.append(dict(id=i, name=name, position=position, rotation=[0,0,0],
                      visible=visible, color=[138,160,186], **kind))
    return i

def stock(name, size, **args):
    return add(name, shape=dict(type='box',width=size[0],height=size[1],depth=size[2]), **args)

def fixture(name):
    path = out/(name+'.solid')
    path.write_text(json.dumps(dict(format='solid-document', version=4, units='mm',
                                    items=items, next_id=len(items)+1)))
    return path

def wait(fn, what):
    end=time.monotonic() + HANG_SECONDS
    while time.monotonic()<end:
        value=fn()
        if value: return value
        time.sleep(.08)
    raise AssertionError(what)

class Window:
    def rc(self,*args):
        r=subprocess.run([remote,str(self.p.pid),*args],text=True,capture_output=True,timeout=HANG_SECONDS)
        r.check_returncode()
        return r.stdout
    def ui(self): return self.rc('ui')
    def press(self,name):
        result=self.rc('ui','act',f'q=role=button name="{name}"','press','wait=1')
        assert 'handled:' in result,(name,result)
    def rect(self,name,role='button'):
        text=self.rc('ui','find',f'q=role={role} name="{name}"') if name else self.rc('ui','find','role='+role)
        match=re.search(r' (\d+),(\d+) (\d+)x(\d+)',text)
        assert match, (name,text)
        return tuple(map(int,match.groups()))
    def click(self,x,y,shift=False):
        for k in ['move','click']:
            self.rc('mouse','k='+k,'x='+str(round(x)),'y='+str(round(y)),f'shift={int(shift)}','wait=1')
    def field(self,n,value):
        node=self.rc('ui','find','role=text_field',f'nth={n}')
        m=re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?',node)
        assert m,node
        self.rc('ui','type','node='+m[1],f't={value}','from=0',f'to={len(m[2] or "")}')
        self.rc('key','c=ReturnKey','wait=1')
    def select(self,name):
        wait(lambda:f'button "{name}"' in self.ui(),name)
        self.press(name)
    def volume(self,name,expected):
        self.select(name)
        def settled():
            tree=self.ui()
            if 'checking exact geometry' in tree: return False
            match=re.search(r'\bvolume ([\d.]+) mm3',tree)
            if match and 'approximate:' not in tree and 'about ' not in tree:
                value=float(match[1])
                if abs(value-expected)<.00051: return value
        value=wait(settled,f'{name}: expected exact volume {expected:.3f} mm3')
        print(f'ok   {name}: {value:.3f} mm3',flush=True)
        return value
    def pick(self,view,u,v,shift=False,frame=False,depth=0,zoom=False):
        if frame:
            self.press(view); self.press('Fit')
        x,y,w,h=self.rect(None,'canvas')
        # Orthographic Fit frames the bounding sphere at 1.08 radii.
        half=min(math.atan(math.tan(math.radians(16))*w/h),math.radians(16))
        scale=h*math.sin(half)/(1.08*math.tan(math.radians(16))*math.hypot(*size))
        # Sketch editing uses a perspective view. A face at a different depth
        # than the fitted target has a different scale in its sketch plane.
        distance=1.08*math.hypot(*size)/(2*math.sin(half))
        scale*=distance/(distance+depth)
        px,py=x+w/2+u*scale,y+h/2-v*scale
        if zoom:
            # Zoom about the hit so the middle of a 2 mm rim clears the edge picker.
            self.rc('mouse','k=scroll',f'x={round(px)}',f'y={round(py)}','dy=-420','dx=0','wait=1')
        self.click(px,py,shift)

@contextlib.contextmanager
def opened(file):
    w=Window()
    with file.with_suffix('.log').open('a') as log:
        w.p=subprocess.Popen([app,'--remote',file],env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',
                MAKEPAD_WINDOW='1320x820@1',SOLID_ENGINE_TRACE='1'),stdout=log,stderr=log)
        try:
            def ready():
                return subprocess.run([remote,str(w.p.pid),'ui','find','role=canvas'],capture_output=True, timeout=HANG_SECONDS).stdout.startswith(b'#')
            wait(ready,'window')
            yield w
        except BaseException:
            if w.p.poll() is None: (out/'failed.ui').write_text(w.ui())
            raise
        finally:
            if w.p.poll() is None: w.rc('quit'); w.p.wait(timeout=HANG_SECONDS)
            assert w.p.returncode==0

size=(100,40,70)
spots=[(x,z) for x in (-38,38) for z in (-23,23)]
file=fixture('enclosure')
pi=math.pi
def area(l,w,r): return l*w-(4-pi)*r*r
def tray(l,t): return area(l,70,6)*40-area(l-2*t,70-2*t,6-t)*(40-t)
def bevel(l): return (2*(l+70-24)+2*pi*6)/2-pi/3
with opened(file) as w:
    w.press('Box')
    w.select('Box 1')
    for i,dimension in enumerate(size,1): w.field(i,dimension)
    w.field(0,'Stock')
    w.volume('Stock',280000)
    w.press('Select')
    for i,view in enumerate(['Front','Back']):
        w.pick(view,-50,0,bool(i),True); w.pick(view,50,0,True)
    w.press('Fillet')
    w.select('Fillet 1'); w.field(1,6)
    w.volume('Fillet 1',area(100,70,6)*40)
    w.pick('Top',0,0,frame=True)
    w.press('Shell')
    volume=tray(100,2)
    w.volume('Shell 1',volume)
    w.pick('Top',0,0,frame=True)
    w.press('Sketch on Face')
    for x,z in spots:
        w.press('Circle')
        w.pick(None,x,z,depth=18)
        w.field(0,8)
    w.press('Finish Sketch')
    w.press('Extrude')
    w.select('Extrude 1'); w.field(1,30)
    w.volume('Extrude 1',4*pi*4**2*30)
    volume+=4*pi*4**2*30
    w.volume('Union 1',volume)
    w.pick('Top',38,23,frame=True)
    w.press('Sketch on Face')
    for x,z in spots:
        w.press('Circle')
        w.pick(None,x,z,depth=-12)
        w.field(0,3)
    w.press('Finish Sketch')
    w.press('Extrude Cut')
    w.select('Extrude 2'); w.field(1,12)
    w.volume('Extrude 2',4*pi*1.5**2*12)
    volume-=4*pi*1.5**2*12
    w.volume('Cut 1',volume)
    w.pick('Front',0,0,frame=True)
    w.press('Sketch on Face')
    for i in range(-2,3):
        w.press('Rectangle')
        w.pick(None,8*i-1,-8,depth=-35)
        w.field(0,'2 15')
    w.press('Finish Sketch')
    w.press('Extrude Cut')
    w.select('Extrude 3'); w.field(1,4)
    w.volume('Extrude 3',5*2*15*4)
    volume-=5*2*15*2
    w.volume('Cut 2',volume)
    w.pick('Top',49,0,frame=True,zoom=True)
    w.press('Sketch on Face')
    w.press('Rectangle')
    w.pick(None,47,-5,depth=-20)
    w.field(0,'26 10')
    w.press('Finish Sketch')
    w.press('Extrude Cut')
    w.select('Extrude 4'); w.field(1,6)
    w.volume('Extrude 4',26*10*6)
    volume-=10*6*2
    w.volume('Cut 3',volume)
    w.pick('Bottom',0,35,frame=True)
    w.press('Chamfer')
    w.volume('Chamfer 1',volume-bevel(100))
    w.press('Iso'); w.press('Fit')
    w.rc('grab','out='+str(out/'enclosure.png'))
    w.press('Save')
    wait(lambda:file.exists() and any('chamfer' in i for i in json.loads(file.read_text())['items']), 'saved enclosure')
    (out/'original.solid').write_bytes(file.read_bytes())
    w.select('Stock'); w.field(1,140)
    w.volume('Chamfer 1',volume+tray(140,2)-tray(100,2)-bevel(140))
    w.select('Shell 1'); w.field(1,3)
    edited_base=tray(140,3)-4*pi*2.25*12-5*2*15*3-10*6*3-bevel(140)
    edited_volume=w.volume('Chamfer 1',edited_base+4*pi*16*30)
    boss_height=(edited_volume-edited_base)/(4*pi*16)
    print(f'edited enclosure: {edited_volume:.3f} mm3; exposed boss height {boss_height:.3f} mm',flush=True)
    w.press('Save')

def verify_exports(doc,expected):
    path=doc.with_suffix('.stl')
    r=subprocess.run([app,'--export-stl',path,doc],env=dict(os.environ,SOLID_ENGINE_TRACE='1'),
                     capture_output=True,text=True,check=True, timeout=HANG_SECONDS)
    assert 'mesh fallback' not in r.stderr+r.stdout and '[solid-engine] exact volume=' in r.stderr,r.stderr
    data=path.read_bytes(); count=struct.unpack_from('<I',data,80)[0]
    assert count and len(data)==84+count*50
    edges=collections.Counter()
    for *coords,_ in struct.iter_unpack('<12fH',data[84:]):
        a,b,c=[tuple(coords[i:i+3]) for i in (3,6,9)]
        for edge in [(a,b),(b,c),(c,a)]: edges[edge]+=1
    assert all(a!=b and n==1 and edges[b,a]==1 for (a,b),n in edges.items())
    print(f'ok   {doc.stem}: {count} exact STL triangles, all edges paired',flush=True)
    step=doc.with_suffix('.step')
    r=subprocess.run([app,'--export-step',step,doc],env=dict(os.environ,SOLID_ENGINE_TRACE='1'),
                     capture_output=True,text=True,check=True, timeout=HANG_SECONDS)
    assert 'Exported 1 body to ' in r.stdout and 'mesh fallback' not in r.stderr,r.stdout+r.stderr
    trace=doc.with_suffix('.step.log')
    trace.write_text(r.stdout+r.stderr)
    reader=root/'crates/engine/tests/step_readback/check.py'
    checked=subprocess.run([sys.executable,'-B',reader,step,'--trace',trace],capture_output=True,text=True,check=True, timeout=HANG_SECONDS)
    bodies=json.loads(checked.stdout)
    assert len(bodies)==1 and abs(bodies[0]['volume']-expected)<.0005,bodies
    print(f"ok   {doc.stem}: one STEP solid, {bodies[0]['faces']} faces, {bodies[0]['volume']:.3f} mm3",flush=True)

verify_exports(out/'original.solid',volume-bevel(100))
verify_exports(file,edited_base+4*pi*16*30)
# The sketch circles have their specified locations, independent of mass.
saved=json.loads((out/'original.solid').read_text())
for name,radius in [('Sketch 1',4),('Sketch 2',1.5)]:
    by_id=next(i['sketch'] for i in saved['items'] if i['name']==name)
    drawn=[c for c in by_id['curves'] if not c.get('construction')]
    points={p['id']:p['at'] for p in by_id['points']}
    assert len(drawn)==4 and all(c['radius']==radius for c in drawn)
    centres=sorted((tuple(points[c['center']]) for c in drawn),key=lambda p:(round(p[0]),p[1]))
    assert all(math.dist(p,q)<1e-11 for p,q in zip(centres,sorted(spots))),centres
    if name=='Sketch 2':
        # Each bore now snaps to its boss rim and keeps the same centre.
        rims={c['id']:c for c in by_id['curves'] if c.get('construction')}
        assert len(rims)==4 and all(c['radius']==4 for c in rims.values())
        assert set(rims)=={r[0] for r in by_id['part_curves']}
        assert sorted(tuple(points[c['center']]) for c in drawn)==sorted(tuple(points[c['center']]) for c in rims.values())

changed=json.loads(file.read_text())
by_name={i['name']:i for i in saved['items']}
after_by_name={i['name']:i for i in changed['items']}
vent_points=[p['at'] for p in by_name['Sketch 3']['sketch']['points']]
assert sorted(set(x for x,_ in vent_points))==[8*i+j for i in range(-2,3) for j in (-1,1)]
ys=sorted(set(y for _,y in vent_points))
assert len(vent_points)==20 and len(ys)==2 and ys[1]-ys[0]==15
for name,role in [('Sketch 1','inner face'),('Sketch 4','top')]:
    face=by_name[name]['pick_names'][0]
    assert face['faces'][0]['role']==role and after_by_name[name]['pick_names'][0]==face
    assert 'support' in by_name[name]['sketch']
assert by_name['Sketch 1']['pick_names'][0]['faces'][0]['parents'][0]['role']=='bottom'
print('ok   saved boss and notch sketches retain their floor and rim names',flush=True)

# Multiple openings are selected in the viewport and saved as matching named picks.
for count, expected in [(2,30000-48*28*16),(3,30000-48*28*18)]:
    size=(50,30,20)
    items.clear()
    stock('Blank',size)
    path=fixture(f'{count}-openings')
    with opened(path) as w:
        w.volume('Blank',30000)
        w.press('Select')
        for i,view in enumerate(['Right','Top','Front'][:count]):
            w.pick(view,0,0,shift=i>0,frame=True)
        w.press('Shell')
        w.volume('Shell 1',expected)
        w.press('Save')
    saved=json.loads(path.read_text())
    feature=next(i for i in saved['items'] if 'shell' in i)
    assert saved['version']==20 and len(feature['shell']['open'])==count
    assert len(feature['pick_names'])==count and all(feature['pick_names'])
    with opened(path) as w: w.volume('Shell 1',expected)

# The same 6 mm corners drawn as sketch arcs and extruded in a single feature.
items.clear()
size=(100,40,70)
q=6/math.sqrt(2)
loop=dict(id=1,type='path',start=[44,-35],segments=[
    dict(type='arc',through=[44+q,-29-q],to=[50,-29]),dict(type='line',to=[50,29]),
    dict(type='arc',through=[44+q,29+q],to=[44,35]),dict(type='line',to=[-44,35]),
    dict(type='arc',through=[-44-q,29+q],to=[-50,29]),dict(type='line',to=[-50,-29]),
    dict(type='arc',through=[-44-q,-29-q],to=[-44,-35])])
sk=add('Round sketch',sketch=dict(plane='xz',outlines=[loop]))
add('Extrusion',extrude=dict(sketch=sk,height=40,both=False))
with opened(fixture('sketch-arcs')) as w:
    w.volume('Extrusion',area(100,70,6)*40)
    w.press('Select')
    w.pick('Top',0,0,frame=True)
    w.press('Shell')
    w.volume('Shell 1',tray(100,2))

# The exact offset fails when a narrow neck closes and splits the cavity.
items.clear()
points=[[0,0],[20,0],[20,9],[30,9],[30,0],[50,0],[50,20],[30,20],[30,11],[20,11],[20,20],[0,20]]
sk=add('Neck sketch',sketch=dict(plane='xy',outlines=[dict(id=1,type='path',start=points[0],
       segments=[dict(type='line',to=p) for p in points[1:]])]))
body=add('Neck stock',extrude=dict(sketch=sk,height=10,both=False))
add('Thin neck',shell=dict(source=body,thickness=2,open=dict(point=[5,5,10],normal=[0,0,1])),suppressed=False)
with opened(fixture('narrow-neck')) as w:
    w.select('Thin neck')
    reason='the exact kernel could not offset the shell walls inward by 2 mm'
    def fallback():
        tree=w.ui()
        return 'about 4104 mm3' in tree and reason in tree
    wait(fallback,'two remaining cavities and the reason exact offset failed')
    print('ok   narrow neck: about 4104 mm3; '+reason,flush=True)
print('PASS')
PY
demo_passed
