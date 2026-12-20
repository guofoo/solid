#!/bin/sh
# Holes at the points of a sketch (the Hole Wizard's positions) on the hidden window.
set -eu
unset SOLID_DATA_DIR
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.31.XXXXXX")}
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
        match = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
        assert match, node
        assert 'handled:' in self.rc('ui', 'type', f'node={match[1]}', f't={text}', 'from=0', f'to={len(match[2] or str())}')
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

def box(i, name, pos, dims):
    return item(i, name, pos, shape=dict(type='box', width=dims[0], height=dims[1], depth=dims[2]))

def equal_volume(w, value):
    measured = wait(w.volume, lambda v: abs(v-value) < .002, f'exact volume {value}')
    assert abs(measured-value) < .002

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

def angle_bracket(length, name):
    profile = [(0,0),(60,0),(60,6),(6,6),(6,60),(0,60)]
    point_ids = list(range(1,7))
    sketch = dict(plane='xy', next_ids=[7,7,1],
                  points=[dict(id=i, at=p) for i,p in zip(point_ids,profile)],
                  curves=[dict(id=i, number=i, type='line', a=i, b=i%6+1) for i in point_ids],
                  constraints=[], outlines=[dict(id=1,curves=point_ids)])
    return [item(1,'L profile',sketch=sketch),
            item(2,name,extrude=dict(sketch=1,height=length,both=True,draft=0))]

def selected(w, name):
    w.expect(f'button "{name}"')
    w.press(name)
    w.expect(f'text_field ="{name}"')

def shift_row(w, name):
    node = w.rc('ui','find',f'q=role=button name="{name}"')
    assert node, name
    x,y,width,height=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',node).groups())
    w.rc('mouse','k=click',f'x={x+width//2}',f'y={y+height//2}','shift=1','wait=1')

def shift_click(w, point):
    x,y=point
    w.rc('mouse','k=move',f'x={x}',f'y={y}','wait=1')
    w.rc('mouse','k=click',f'x={x}',f'y={y}','shift=1','wait=1')

def point(w, u, v, shift=False):
    x,y,width,height = w.canvas()
    scale = min(width, height) / 200
    target = round(x+width/2+u*scale), round(y+height/2-v*scale)
    shift_click(w, target) if shift else w.click(*target)

def key(w, key):
    w.rc('key',f'c={key}','wait=1')

def toggle(w,name):
    assert 'handled:' in w.rc('ui','act',f'q=role=check_box name="{name}"','toggle','wait=1')

def dimension(w, *picks):
    for i, (u,v) in enumerate(picks):
        point(w,u,v,shift=i==0 and len(picks)==2)
    w.expect('Type its value and press Return')

def save(w,path):
    w.press('Save')
    w.expect('Saved '+str(path))


def row(w,label,name):
    w.expect(f'button "{label}"')
    w.press(label)
    w.expect(f'text_field ="{name}"')

def press_matching(w,pattern):
    tree=wait(w.ui,lambda t: re.search(pattern,t),pattern)
    w.press(re.search(pattern,tree)[1])

def rims(w,stock,points):
    # The other holes are where they were: each click lands on a counterbore rim.
    w.press('Top')
    w.press('Fit')
    w.press('Select')
    for p in points:
        w.click(*screen(w,stock,p,'Top'))
        w.expect('Selected: 1 edge')
    key(w,'Escape')

def specify(w,kind,size):
    # Name, diameter, depth and the two rows of the positions precede the hole kind and size.
    w.enter(5,kind)
    w.field(5,kind)
    w.enter(6,size)
    w.field(6,size)

def counterbore(drill,bore,seat,thickness):
    return math.pi*((drill/2)**2*thickness+((bore/2)**2-(drill/2)**2)*seat)

def holes_at(w,stock,centres,diameter,y):
    # Every hole's rim, picked in the top view where the sketch put it.
    w.press('Top')
    for x,z in centres:
        w.click(*screen(w,stock,(x+diameter/2,y,z),'Top'))
        w.expect('Selected: 1 edge')

plate = out/'plate.solid'
fixture(plate,[box(1,'Plate',(0,0,0),(100,10,60))],10)
stock=((-50,-5,-30),(50,5,30))
top=lambda w,p: screen(w,stock,p,'Top',5)
m5=counterbore(5.5,10,5.4,10)
corners=[(40,20),(40,-20),(-40,20),(-40,-20)]
with opened(plate,'plate') as w:
    selected(w,'Plate')
    equal_volume(w,60000)
    # 1. Sketch on the top face; four points, each 10 from its two nearest edges.
    w.press('Top')
    w.click(*screen(w,stock,(-14,5,8),'Top'))
    w.expect('Selected: 1 face')
    w.press('Sketch on Face')
    w.expect('Pick a support edge or face')
    w.press('Point')
    w.expect('Point: click to place a point')
    for x,z in corners:
        w.click(*top(w,(x,5,z)))
        w.expect('Point added')
    w.press('Dimension')
    added=0
    for x,z in corners:
        for edge in [(50 if x>0 else -50,5,z),(x,5,30 if z>0 else -30)]:
            w.click(*top(w,(x,5,z)))
            w.expect('Dimension: click another point')
            w.click(*top(w,edge))
            added+=1
            wait(w.ui,lambda t: t.count('button "Distance Point')==added and '= 10 mm' in t,f'{added} distances of 10 mm')
    key(w,'Escape')
    w.press('Finish Sketch')
    w.expect('Sketch 1: 4 points. Press Hole to drill at each')
    w.frame('four-points')
    # 2. Hole with the sketch selected: one feature at the four points.
    selected(w,'Sketch 1')
    w.press('Hole')
    # The Hole's own receipt says its full count (N-165).
    w.expect('Created Hole 1: at the 4 points of sketch 1. 4 of 4 holes cut')
    row(w,'Hole 1 (4 of 4 cut)','Hole 1')
    w.expect('At the 4 points of Sketch 1')
    specify(w,'Counterbore','M5')
    equal_volume(w,60000-4*m5)
    assert 'button "Hole 2"' not in w.ui()
    w.press('Iso')
    w.frame('four-counterbores')
    print('ok  1-2 four counterbored M5 holes in one Hole: %.3f mm3' % (60000-4*m5),flush=True)
    # 3. A fifth point at the origin; one 10 becomes 15 and only that hole moves.
    w.press('Edit points')
    w.expect('Point: click to place a point')
    w.click(*top(w,(0,5,0)))
    w.expect('Point added')
    w.press('Distance Point 1 to Line 1 = 10 mm')
    w.enter(2,'15')
    w.expect('Distance Point 1 to Line 1 = 15 mm')
    w.press('Finish Sketch')
    # The full count is the row's (N-165): the tree reads 5 of 5 where the bar read it.
    row(w,'Hole 1 (M5 counterbore, 5 of 5 cut)','Hole 1')
    equal_volume(w,60000-5*m5)
    w.press('Top')
    w.frame('five-holes')
    print('ok  3 five holes, one moved 5 mm: %.3f mm3' % (60000-5*m5),flush=True)
    # 4. The plate grows to 140: each hole keeps its distances to its own edges.
    selected(w,'Plate')
    w.enter(1,'140')
    row(w,'Hole 1 (M5 counterbore, 5 of 5 cut)','Hole 1')
    equal_volume(w,84000-5*m5)
    print('ok  4 plate 140 long, holes follow their edges: %.3f mm3' % (84000-5*m5),flush=True)
    stock2=((-70,-5,-30),(70,5,30))
    stock3=((-70,-5,-30),(70,15,30))
    rims(w,stock2,[(-55,5,20),(-55,5,-20)])
    # 5. A boss on the top, 50 from the left edge; a point snapped to the centre of its rim
    # is a tapped M4 hole on the boss's axis, and stays there when the boss moves.
    # Fit before each pick: the screen positions are worked out from the fitted bounds.
    w.press('Top')
    w.press('Fit')
    w.click(*screen(w,stock2,(-20,5,8),'Top'))
    w.expect('Selected: 1 face')
    w.press('Sketch on Face')
    w.expect('Pick a support edge or face')
    w.press('Circle')
    w.click(*screen(w,stock2,(-20,5,0),'Top',5))
    w.enter(0,'16')
    w.expect('Outline added: 1 coincident')
    w.press('Dimension')
    w.click(*screen(w,stock2,(-20,5,0),'Top',5))
    w.expect('Dimension: click another point')
    w.click(*screen(w,stock2,(-70,5,10),'Top',5))
    w.expect('= 50 mm')
    key(w,'Escape')
    w.press('Finish Sketch')
    w.press('Extrude')
    w.expect('button "Union 1"')
    boss=math.pi*64*10
    w.press('Top')
    w.press('Fit')
    w.click(*screen(w,stock3,(-20,15,4),'Top'))
    w.expect('Selected: 1 face')
    w.press('Sketch on Face')
    w.expect('Pick a support edge or face')
    w.press('Point')
    w.click(*screen(w,stock3,(-20,15,0),'Top',10))
    w.expect('Snapped to the part')
    w.press('Finish Sketch')
    w.expect('Sketch 3: 1 point. Press Hole to drill at each')
    selected(w,'Sketch 3')
    w.press('Hole')
    w.expect('Created Hole 2: at the point of sketch 3')
    selected(w,'Hole 2')
    specify(w,'Tapped','M4')
    w.enter(2,'8')
    w.field(2,'8')
    tapped=math.pi*1.65**2*8
    equal_volume(w,84000-5*m5+boss-tapped)
    row(w,'Sketch 2','Sketch 2')
    w.press('Edit Sketch')
    # The editor takes an edit once the sketch is checked against the part as it now is (N-323).
    w.expect('Pick a support edge or face')
    press_matching(w,r'button "([^"]*= 50 mm)"')
    w.enter(2,'40')
    w.expect('= 40 mm')
    w.press('Finish Sketch')
    row(w,'Hole 2 (M4 tapped)','Hole 2')
    equal_volume(w,84000-5*m5+boss-tapped)
    w.press('Top')
    w.press('Fit')
    w.click(*screen(w,stock3,(-30+1.65,15,0),'Top'))
    w.expect('Selected: 1 edge')
    w.press('Iso')
    w.frame('tapped-boss')
    print('ok  5 tapped M4 hole on the moved boss axis: %.3f mm3' % (84000-5*m5+boss-tapped),flush=True)
    # 6. One point deleted: four holes in Hole 1, and the others where they were.
    # The nested Hole may already have a completed inspection in this window.
    labels = ['Hole 1 (M5 counterbore, 5 of 5 cut)', 'Hole 1 (M5 counterbore)']
    tree = wait(w.ui, lambda t: any(f'button "{label}"' in t for label in labels), 'nested M5 Hole')
    row(w, next(label for label in labels if f'button "{label}"' in tree), 'Hole 1')
    w.press('Top')
    w.press('Fit')
    w.press('Edit points')
    w.press('Pick')
    w.click(*screen(w,stock3,(0,5,0),'Top',0))
    # The point is called by the name Edit Sketch gives it, its id (N-367): the four lines
    # taken from the face's edges hold points 5 to 12, so the fifth point added is Point 13,
    # in Properties and in the Delete message alike (before, the message counted it Point 5).
    w.expect('Point 13 at (0, 0)')
    key(w,'Delete')
    w.expect('Deleted Point 13')
    w.press('Finish Sketch')
    w.expect('Sketch 1: 4 points. Hole 1 drills at each')
    final=84000-4*m5+boss-tapped
    row(w,'Hole 2 (M4 tapped)','Hole 2')
    equal_volume(w,final)
    rims(w,stock3,[(-55,5,20),(-55,5,-20)])
    # Where the deleted point was, the top face is whole again.
    w.click(*screen(w,stock3,(0,5,0),'Top'))
    w.expect('Selected: 1 face')
    save(w,plate)
    print('ok  6 four holes after deleting a point: %.3f mm3' % final,flush=True)
with opened(plate,'plate-reopened') as w:
    row(w,'Hole 2 (M4 tapped)','Hole 2')
    equal_volume(w,final)
    saved=json.loads(plate.read_text())
    # Version 33 since v0.32.1: a Hole at sketch points keeps the side its plane is on (N-088).
    assert saved['version']==33, saved['version']
    holes=[i['hole'] for i in saved['items'] if 'hole' in i]
    assert all('sketch' in h and 'at' not in h for h in holes), holes
print('ok  6 saved at version 33 and reopened to the same part',flush=True)
PY
demo_passed
