#!/bin/sh
# Sized holes, named rims and a one-line gusset on the hidden GPU window.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.26.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 -I - "$root" "$out" <<'PY'
import contextlib
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import time

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root, out = (Path(p).resolve() for p in sys.argv[1:])
app = root / 'target/release/solid'
remote = app.with_name('solid-remote')
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1')

def wait(read, accept, description):
    deadline = time.monotonic() + HANG_SECONDS
    while time.monotonic() < deadline:
        value = read()
        if accept(value):
            return value
        time.sleep(.06)
    raise AssertionError(f'{description}: {value}')

class Window:
    def remote(self, *args):
        return subprocess.run([remote, str(self.process.pid), *args], text=True, capture_output=True, timeout=HANG_SECONDS)

    def rc(self, *args):
        result = self.remote(*args)
        result.check_returncode()
        return result.stdout

    def ui(self):
        return self.rc('ui')

    def expect(self, text):
        return wait(self.ui, lambda tree: text in tree, text)

    def press(self, name):
        assert 'handled:' in self.rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1'), name

    def enter(self, index, text):
        node = self.rc('ui', 'find', 'role=text_field', f'nth={index}')
        match = re.search(r'#([a-f0-9]+) text_field ="([^"]*)"', node)
        assert match, node
        assert 'handled:' in self.rc('ui', 'type', f'node={match[1]}', f't={text}', 'from=0', f'to={len(match[2])}')
        self.rc('key', 'c=ReturnKey', 'wait=1')

    def field(self, index, value):
        wait(lambda: self.rc('ui', 'find', 'role=text_field', f'nth={index}'),
             lambda node: f'text_field ="{value}"' in node, f'field {index} = {value}')

    def scroll_panel(self):
        self.rc('mouse', 'k=scroll', 'x=1210', 'y=700', 'dy=560', 'wait=1')

    def canvas(self):
        node = self.rc('ui', 'find', 'role=canvas')
        return tuple(map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups()))

    def click(self, x, y):
        for kind in ('move', 'click'):
            self.rc('mouse', f'k={kind}', f'x={x}', f'y={y}', 'wait=1')

    def frame(self, name):
        path = out / (name + '.png')
        self.rc('mouse', 'k=move', 'x=1040', 'y=755', 'wait=1')
        self.rc('grab', f'out={path}')
        return path

    def volume(self):
        def settled(tree):
            return 'mm, volume ' in tree and 'checking exact geometry' not in tree
        return float(re.search(r'\bvolume ([0-9.]+) mm3', wait(self.ui, settled, 'exact volume'))[1])

@contextlib.contextmanager
def opened(path, label):
    window = Window()
    with (out / (label + '.log')).open('w') as sink:
        window.process = subprocess.Popen([app, '--remote', path], env=env, stdout=sink, stderr=sink)
        def ready():
            if window.process.poll() is not None:
                raise AssertionError(f'{label} exited during launch')
            return window.remote('ui')
        try:
            wait(ready, lambda result: result.returncode == 0 and '3D view' in result.stdout, label)
            yield window
        finally:
            if window.process.poll() is None:
                window.rc('quit')
                window.process.wait(timeout=HANG_SECONDS)
            assert window.process.poll() == 0

def item(i, name, position=(0, 0, 0), **geometry):
    return dict(id=i, name=name, position=position, rotation=(0, 0, 0),
                color=(207, 73, 109), visible=True, **geometry)

def fixture(path, items, version):
    path.write_text(json.dumps(dict(format='solid-document', version=version, units='mm',
                                    next_id=len(items)+1, items=items)))

def screen(w, bounds, point, view, sketch_offset=0):
    x, y, width, height = w.canvas()
    lo, hi = bounds
    center = [(a+b)/2 for a, b in zip(lo, hi)]
    scale = math.tan(math.radians(16))
    half = min(math.atan(scale*width/height), math.radians(16))
    distance = .54*math.dist(lo, hi)/math.sin(half)
    yaw, pitch = dict(Front=(0,0), Back=(math.pi,0), Right=(math.pi/2,0), Left=(-math.pi/2,0),
                      Top=(0,math.pi/2), Iso=(math.pi/4,.6155))[view]
    right = (math.cos(yaw),0,-math.sin(yaw))
    up = (-math.sin(pitch)*math.sin(yaw),math.cos(pitch),-math.sin(pitch)*math.cos(yaw))
    relative = [a-b for a,b in zip(point,center)]
    k = height/(2*scale*(distance-sketch_offset))
    project = lambda v: sum(a*b for a,b in zip(v,relative))
    return round(x+width/2+k*project(right)), round(y+height/2-k*project(up))

pi=math.pi

def selected(w,row,name=None):
    w.expect(f'button "{row}"')
    w.press(row)
    w.expect(f'text_field ="{name or row}"')

def volume(w,expected,label):
    def exact(tree):
        match=re.search(r'\bvolume ([\d.]+) mm3',tree)
        return (match and 'checking exact geometry' not in tree and 'about ' not in tree
                and 'approximate:' not in tree and abs(float(match[1])-expected)<.00051)
    tree=wait(w.ui,exact,label)
    print(f'ok   {label}: {expected:.3f} mm3',flush=True)

def save(w,path):
    w.press('Save')
    wait(lambda:json.loads(path.read_text()),lambda d:d['version']==25,'saved version 25')

def drill(i,name,source,at,diameter,depth=None):
    return item(i,name,hole=dict(source=source,at=dict(point=at,normal=[0,1,0]),diameter=diameter,depth=depth),suppressed=False)

def specify(w,kind,size):
    # Name, diameter, depth, X and Y precede the new fields.
    w.field(5,'Simple')
    w.enter(5,kind)
    w.field(5,kind)
    w.enter(6,size)
    w.field(6,size)

def flange_stock():
    return item(1,'Flange',shape=dict(type='cylinder',radius=50,height=24))

def check_step(path,expected):
    step=path.with_suffix('.step')
    r=subprocess.run([app,'--export-step',step,path],env=dict(env,SOLID_ENGINE_TRACE='1'),text=True,capture_output=True,check=True)
    trace=step.with_suffix('.trace')
    trace.write_text(r.stdout+r.stderr)
    read=subprocess.run([sys.executable, str(root/'crates/engine/tests/step_readback/check.py'),str(step),'--trace',str(trace)],
                        env=dict(os.environ,PYTHONDONTWRITEBYTECODE='1'),text=True,capture_output=True,check=True)
    solids=json.loads(read.stdout)
    assert len(solids)==1 and abs(solids[0]['volume']-expected)<.0005,solids
    print(f"ok   STEP read-back: {solids[0]['volume']:.3f} mm3",flush=True)

flange=out/'flange.solid'
fixture(flange,[flange_stock(),drill(2,'Bolt hole',1,[30,12,0],5)],10)
stock=pi*50**2*24
def cb(drill,bore,depth):
    return pi*((drill/2)**2*24+((bore/2)**2-(drill/2)**2)*depth)
m8=cb(9,15,8.6)
with opened(flange,'flange') as w:
    selected(w,'Bolt hole')
    volume(w,stock-pi*2.5**2*24,'legacy simple hole')
    specify(w,'Counterbore','M8')
    volume(w,stock-m8,'one M8 counterbore')
    w.press('Circular Pattern')
    w.press('Y axis')
    selected(w,'Circular Pattern 1 (6 of 6 cut)','Circular Pattern 1')
    volume(w,stock-6*m8,'six counterbores on the bolt circle')
    w.frame('bolt-circle')
    save(w,flange)
with opened(flange,'flange-reopen') as w:
    selected(w,'Circular Pattern 1 (6 of 6 cut)','Circular Pattern 1')
    volume(w,stock-6*m8,'reopened bolt circle')
check_step(flange,stock-6*m8)

# A second flange carries the two different hole seats and a named rim chamfer.
seats=out/'seats.solid'
fixture(seats,[flange_stock(),drill(2,'Bolt hole',1,[30,12,0],5)],10)
with opened(seats,'seats') as w:
    selected(w,'Bolt hole')
    specify(w,'Counterbore','M8')
    volume(w, stock-m8, 'M8 seat ready for the next face pick')
    w.press('Top'); w.press('Fit')
    w.click(*screen(w,((-50,-12,-50),(50,12,50)),(0,12,0),'Top'))
    w.expect('Selected: 1 face'); w.press('Hole')
    selected(w,'Hole 1')
    specify(w,'Countersink','M6')
    d,r=3.3,6.3  # ISO 15065:2005: an M6 countersink is 12.6 across
    sink=pi*(d*d*24+(r-d)*((r*r+r*d+d*d)/3-d*d))
    volume(w,stock-m8-sink,'M6 countersink plus M8 counterbore')
    w.press('Top');w.press('Fit')
    w.click(*screen(w,((-50,-12,-50),(50,12,50)),(37.5,12,0),'Top'))
    w.expect('Selected: 1 edge')
    w.press('Chamfer')
    selected(w,'Chamfer 1')
    volume(w,stock-m8-sink-pi*(7.5+1/3),'chamfer on the counterbore rim')
    selected(w,'Bolt hole (M8 counterbore)','Bolt hole')
    w.enter(6,'M10')
    selected(w,'Chamfer 1')
    expected=stock-cb(11,18,10.8)-sink-pi*(9+1/3)
    volume(w,expected,'same rim after M8 becomes M10')
    save(w,seats)
with opened(seats,'seats-reopen') as w:
    selected(w,'Chamfer 1')
    volume(w,expected,'reopened M10 chamfer')
    assert 'saved point' not in w.ui()

enclosure=out/'enclosure.solid'
items=[item(1,'Outer box',shape=dict(type='box',width=100,height=40,depth=70)),
       item(2,'Open shell',shell=dict(source=1,thickness=2,open=dict(point=[0,20,0],normal=[0,1,0])),suppressed=False)]
spots=[(x,z) for x in [-38,38] for z in [-23,23]]
for i,(x,z) in enumerate(spots,3):
    items.append(item(i,'Boss '+str(i-2),[x,-3,z],shape=dict(type='cylinder',radius=4,height=30)))
items.append(item(7,'Enclosure bosses',combine=dict(mode='union',inputs=[2,3,4,5,6])))
for i,(x,z) in enumerate(spots,8):
    items.append(drill(i,f'Drill {i-7}',i-1,[x,12,z],3,12))
fixture(enclosure,items,10)
tray=100*70*40-96*66*38+4*pi*4**2*30
with opened(enclosure,'taps') as w:
    for i in range(1,5):
        selected(w,f'Drill {i}')
        specify(w,'Tapped','M3')
        w.expect(f'button "Drill {i} (M3 tapped)"')
        w.expect('static_text "M3 tapped"')
        w.field(1,'2.5')
        volume(w,tray-pi*1.25**2*12*i,f'{i} M3 tapped bosses')
    save(w,enclosure)
with opened(enclosure,'taps-reopen') as w:
    selected(w,'Drill 4 (M3 tapped)','Drill 4')
    volume(w,tray-4*pi*1.25**2*12,'reopened tapped enclosure')

def footprint(n,width):
    coords=[[0,-40],[width,-40],[width,40],[0,40]]
    return item(n,'Footprint '+str(n),sketch=dict(plane='xz',next_ids=[5,5,1],
        points=[dict(id=i+1,at=p) for i,p in enumerate(coords)],
        curves=[dict(id=i+1,number=i+1,type='line',a=i+1,b=(i+1)%4+1) for i in range(4)],
        constraints=[],outlines=[dict(id=n,curves=[1,2,3,4])]))

def bracket_stock():
    return [footprint(1,60),item(2,'Base',extrude=dict(sketch=1,height=6,both=False,draft=0)),
            footprint(3,6),item(4,'Wall',extrude=dict(sketch=3,height=60,both=False,draft=0)),
            item(5,'Angle',combine=dict(mode='union',inputs=[2,4])),
            item(6,'Inset plane',plane=dict(base='xy',offset=30))]

def rib_line(points):
    return item(7,'Gusset line',plane_link=dict(plane=6,separate=False),sketch=dict(plane='xy',next_ids=[3,2,1],
        points=[dict(id=i+1,at=p) for i,p in enumerate(points)],
        curves=[dict(id=1,number=1,type='line',drawing=True,a=1,b=2)],constraints=[],outlines=[]))

bracket=out/'bracket.solid'
fixture(bracket,bracket_stock(),19)
with opened(bracket,'bracket') as w:
    selected(w,'Angle');volume(w,54720,'80 mm angle')
    w.press('Front'); w.press('Fit')
    selected(w,'Inset plane'); w.press('Sketch on Face')
    w.expect('Finish Sketch')
    w.expect('Pick a support edge or face')
    ends=[(6,36,30),(36,6,30)]
    for point in ends:
        w.click(*screen(w,((0,0,-40),(60,60,40)),point,'Front',30))
    w.rc('key','c=Escape','wait=1')
    w.press('Pick')
    # Test the Rib's automatic closure with a free sketch line. A click on
    # the projected wall or base now ties the endpoint to that part surface.
    for point in ends:
        w.click(*screen(w,((0,0,-40),(60,60,40)),point,'Front',30))
        w.press('Release Reference')
        w.expect('Released the relation to the part.')
    w.press('Finish Sketch'); w.press('Rib')
    selected(w,'Rib 1')
    volume(w,54720+30*30*6/2,'centred 6 mm gusset')
    selected(w,'Wall');w.enter(1,'80')
    selected(w,'Base');w.enter(1,'8')
    selected(w,'Rib 1')
    expected=80*(60*8+6*(80-8))+28*28*6/2
    volume(w,expected,'gusset closed against the taller wall and thicker base')
    w.press('Iso');w.press('Fit');w.frame('gusset')
    save(w,bracket)
with opened(bracket,'bracket-reopen') as w:
    selected(w,'Rib 1');volume(w,expected,'reopened gusset')
bad=out/'open-line.solid'
fixture(bad,bracket_stock()+[rib_line([[6,36],[36,38]])],19)
with opened(bad,'unclosed') as w:
    selected(w,'Gusset line');w.press('Rib')
    w.expect('the line does not reach the part')
    assert 'button "Rib 1"' not in w.ui()
    selected(w,'Angle');volume(w,54720,'open rib refused, stock preserved')
PY
demo_passed
