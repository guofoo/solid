#!/bin/sh
# Drive the release window on real saved parts. Measurements are read after refinement.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.15.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 - "$root" "$out" <<'PY'
from contextlib import contextmanager
from pathlib import Path
import json, math, os, re, subprocess, sys, time

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root, out = map(lambda p: Path(p).resolve(), sys.argv[1:])
app = root/'target/release/solid'
remote = root/'target/release/solid-remote'

def item(i, name, **kind):
    return dict(id=i, name=name, position=[0,0,0], rotation=[0,0,0],
                visible=True, color=[138,160,186], **kind)

def file(label, items, version=3):
    path = out/(label+'.solid')
    path.write_text(json.dumps(dict(format='solid-document', units='mm', version=version,
                                    next_id=max(i['id'] for i in items)+1, items=items)))
    return path

def wait(read, predicate, label):
    end=time.monotonic() + HANG_SECONDS
    while time.monotonic()<end:
        value=read()
        if predicate(value):
            return value
        time.sleep(.07)
    raise AssertionError(f'{label}\n{value}')

class Window:
    def rc(self,*args):
        return subprocess.run([remote,str(self.proc.pid),*args],capture_output=True,text=True,timeout=HANG_SECONDS).stdout
    def tree(self): return self.rc('ui')
    def sees(self,text):
        return wait(self.tree,lambda tree:text in tree,text)
    def press(self,name):
        self.sees(f'button "{name}"')
        assert 'handled:' in self.rc('ui','act',f'q=role=button name="{name}"','press','wait=1'), name
    def toggle(self,name):
        assert 'handled:' in self.rc('ui','act',f'q=role=check_box name="{name}"','toggle','wait=1'), name
    def field(self,index,text):
        node=self.rc('ui','find','role=text_field',f'nth={index}')
        m=re.search(r'#([0-9a-f]+) text_field(?: ="([^"]*)")?',node)
        assert m,node
        assert 'handled:' in self.rc('ui','type',f'node={m[1]}',f't={text}','from=0',f'to={len(m[2] or "")}')
        self.rc('key','c=ReturnKey','wait=1')
    def measure(self,name,want,size=None):
        self.press(name)
        expected=f'{want:.3f}'.rstrip('0').rstrip('.')
        def matches(t):
            line=f'volume {expected} mm3'
            return line in t and 'checking exact geometry' not in t and (size is None or size+' mm, '+line in t)
        tree=wait(self.tree,matches,f'{name} volume {expected}, size {size}')
        return re.search(r'area ([\d.]+) mm2, centre \(([^)]+)\)',tree).groups()
    def centre(self):
        m=re.search(r'(\d+),(\d+) (\d+)x(\d+)',self.rc('ui','find','role=canvas'))
        assert m
        x,y,w,h=map(int,m.groups())
        for event in ('move','click'):
            self.rc('mouse',f'k={event}',f'x={x+w//2}',f'y={y+h//2}','wait=1')
    def view(self,which):
        self.press(which)
        self.rc('key','c=KeyF','wait=1')
    def circle_on(self,view,radius):
        self.press('Select')
        self.view(view)
        self.centre()
        self.sees('Picked: 1 face')
        self.press('Sketch on Face')
        self.sees('Line: click the corners')
        self.press('Circle')
        self.centre()
        self.field(0,2*radius)
        self.sees('1 closed outline, area')
        self.press('Finish Sketch')
        self.sees('Extrude adds to the support body')
    def frame(self,name):
        self.view('Iso')
        path=out/(name+'.png')
        self.rc('grab','out='+str(path))
        assert path.stat().st_size>1000
    def save(self,path,version=16):
        self.press('Save')
        return wait(lambda:json.loads(path.read_text()),lambda d:d['version']==version and any('support' in i.get('sketch',{}) for i in d['items']),f'version {version} saved')

@contextmanager
def opened(path):
    w=Window()
    with (out/(path.stem+'.log')).open('a') as log:
        w.proc=subprocess.Popen([app,'--remote',path],env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1'),stdout=log,stderr=log)
        try:
            w.sees('button "Select"')
            yield w
        finally:
            if w.proc.poll() is None:
                w.rc('quit')
                w.proc.wait(timeout=HANG_SECONDS)
            assert w.proc.poll() is not None

def plate():
    return [item(1,'Sketch 1',sketch=dict(plane='xz',outlines=[dict(type='rect',id=1,center=[0,0],size=[60,40])])),
            item(2,'Extrude 1',extrude=dict(sketch=1,height=10,both=False))]

for cut in [False,True]:
    path=file('pocket' if cut else 'boss',plate())
    root_name='Cut 1' if cut else 'Union 1'
    remaining=-3 if cut else 8
    with opened(path) as w:
        w.measure('Extrude 1',24000)
        w.circle_on('Top',8)
        w.press('Extrude Cut' if cut else 'Extrude')
        w.press('Extrude 2')
        w.field(1,abs(remaining))
        for thick in [10,4,20]:
            w.press('Extrude 1')
            w.field(1,thick)
            v=2400*thick+math.pi*64*remaining
            w.measure(root_name,v,f'60 x {thick+max(0,remaining)} x 40')
        w.frame(path.stem+'-20mm')
        # Turn the original plate, underneath the Union/Cut. Its sketch follows too.
        w.press('Extrude 1')
        w.field(9,-90)
        final=w.measure(root_name,v,f'{20+max(0,remaining)} x 60 x 40')
        data=w.save(path,28 if cut else 26)
        if cut:
            assert next(i['combine'] for i in data['items'] if i['name']==root_name)['negative_default']
        assert next(i['sketch']['support']['body'] for i in data['items'] if 'support' in i.get('sketch',{}))==2
        w.frame(path.stem+'-turned')
    with opened(path) as w:
        assert w.measure(root_name,v)==final
        w.press('Select')
        w.view('Top')
        # Its first sketch can see the finished part, which depends on that sketch.
        w.press('Sketch 1')
        w.press('Use Pick')
        w.centre()
        w.sees('Picked: 1 face')
        w.press('Use Pick')
        assert ' * - Solid' not in w.sees('A sketch cannot follow a face that depends on that sketch')
        assert w.measure(root_name,v)==final
    print('ok  '+path.stem+' at 10, 4 and 20 mm, turned, saved and reopened',flush=True)

def box(i,name,w,h,d):
    return item(i,name,shape=dict(type='box',width=w,height=h,depth=d))

with opened(file('side',[box(1,'Plate',60,20,40)])) as w:
    w.measure('Plate',48000)
    w.circle_on('Right',3)
    w.press('Extrude')
    w.sees('button "Union 1"')
    w.press('Plate')
    w.field(1,100)
    w.measure('Union 1',80000+math.pi*9*10,'110 x 20 x 40')
    w.frame('side-100mm')
print('ok  side sketch follows a wider plate',flush=True)

stock=box(1,'Plate',60,20,40)
tool=box(2,'Slab',80,8,60)
tool['position'][1]=10
trim=item(3,'Cut 1',combine=dict(mode='cut',inputs=[1,2]),suppressed=True)
with opened(file('repair',[stock,tool,trim],11)) as w:
    w.measure('Cut 1 (suppressed)',48000)
    w.circle_on('Top',3)
    w.press('Extrude')
    w.measure('Union 1',48000+math.pi*90)
    w.press('Cut 1 (suppressed)')
    w.toggle('Suppressed')
    w.press('Sketch 1 (failed)')
    w.sees('the top of Plate is gone')
    w.sees('Extrude 1 (waiting for ')
    w.view('Top')
    w.press('Use Pick')
    w.centre()
    w.sees('Picked: 1 face')
    w.press('Use Pick')
    w.sees('Updated Sketch 1. It moved from the top of Plate to')
    w.measure('Union 1',38400+math.pi*90,'60 x 26 x 40')
    w.frame('repaired-on-cut')
print('ok  cap removed, waiting feature, Use Pick and rebuild',flush=True)

legacy=plate()
circle=item(3,'Sketch 2',sketch=dict(plane='xz',outlines=[dict(id=2,type='circle',center=[0,0],radius=8)]))
circle['position'][1]=10
legacy.extend([circle,item(4,'Boss',extrude=dict(sketch=3,height=8,both=False))])
old=file('fixed-plane',legacy)
with opened(old) as w:
    before=w.measure('Boss',math.pi*512)
    w.press('Extrude 1')
    w.field(1,4)
    assert w.measure('Boss',math.pi*512)==before
    w.press('Select')
    w.view('Bottom')
    w.press('Sketch 2')
    w.press('Use Pick')
    w.centre()
    w.sees('Picked: 1 face')
    w.press('Use Pick')
    w.sees('Updated Sketch 2. It is now on the bottom of Extrude 1')
    assert abs(float(w.measure('Boss',math.pi*512)[1].split(',')[1])+4)<.001
    w.save(old)
print('ok  older sketch keeps its saved placement until Use Pick attaches it',flush=True)
PY
demo_passed
