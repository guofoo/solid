#!/bin/sh
# Command-first dimensions, fixed datums and repeated features on the hidden window.
set -eu
unset SOLID_DATA_DIR
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.30.XXXXXX")}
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

def dimension(w, *picks, place=None):
    for i, (u,v) in enumerate(picks):
        point(w,u,v,shift=i==0 and len(picks)==2)
    if place is not None:
        w.expect('empty space for length')
        point(w,*place)
    w.expect('Type its value and press Return')

def save(w,path):
    w.press('Save')
    w.expect('Saved '+str(path))

rect = out/'centre.solid'
fixture(rect,[],10)
with opened(rect,'centre') as w:
    w.press('Sketch Front')
    w.expect('Line: click the corners')
    w.press('Rectangle')
    point(w,-48,-33)
    point(w,52,37)
    w.expect('Outline added')
    w.press('Dimension')
    w.expect('Dimension: click')
    dimension(w,(16,-33),place=(16,-48))
    w.expect('Length 1 =')
    w.enter(2,'100')
    dimension(w,(52,17),place=(68,17))
    w.expect('Length 2 =')
    w.enter(2,'70')
    dimension(w,(0,0),(16,-33))
    w.expect('Distance Origin to Line 1')
    w.expect('text_field ="33" focusable,focused')
    w.rc('text','t=35','wait=1')
    key(w,'ReturnKey')
    w.expect('Distance Origin to Line 1 = 35 mm')
    dimension(w,(0,0),(52,17))
    w.expect('Distance Origin to Line 2')
    w.expect('text_field ="52" focusable,focused')
    w.rc('text','t=50','wait=1')
    key(w,'ReturnKey')
    w.expect('Distance Origin to Line 2 = 50 mm')
    w.expect('Fully constrained')
    w.frame('centred-dimensions')
    key(w,'Escape')
    w.expect('Dimension cancelled')
    w.press('Finish Sketch')
    w.press('Extrude')
    selected(w,'Extrude 1')
    equal_volume(w,70000)
    w.expect('centre (0, 0, 5)')
    toggle(w,'Reverse Direction')
    w.expect('Extrusion direction reversed')
    equal_volume(w,70000)
    w.expect('centre (0, 0, -5)')
    w.press('Undo')
    w.expect('centre (0, 0, 5)')
    w.press('Redo')
    w.expect('centre (0, 0, -5)')
    w.enter(1,'-12')
    w.expect('Use Reverse Direction to change sides')
    w.field(1,'10')
    w.enter(1,'12')
    w.field(1,'12')
    w.expect('check_box "Reverse Direction" on')
    equal_volume(w,84000)
    w.expect('centre (0, 0, -6)')
    w.frame('reverse-depth')
    w.enter(1,'10')
    equal_volume(w,70000)
    toggle(w,'Reverse Direction')
    w.expect('centre (0, 0, 5)')
    save(w,rect)
    assert json.loads(rect.read_text())['version']==26
with opened(rect,'centre-reopened') as w:
    selected(w,'Extrude 1')
    equal_volume(w,70000)
    w.expect('centre (0, 0, 5)')
print('ok  command-first lengths, two origin distances, centre and extrusion reverse/undo/redo/reopen',flush=True)

picks = out/'picks.solid'
fixture(picks,[],10)
with opened(picks,'picks') as w:
    w.press('Sketch Front')
    w.press('Circle')
    point(w,28,16)
    w.enter(0,'10')
    # A typed circle is held by the diameter typed (smalls2 D.3).
    w.expect('Outline added: 1 diameter dimension')
    w.press('Dimension')
    point(w,33,16)
    w.expect('The driving dimension is redundant')
    w.expect('Diameter 1 = 10 mm')
    dimension(w,(28,16),(0,0))
    w.expect('Distance 1 =')
    key(w,'Escape')
    w.expect('Dimension cancelled')
    w.press('Centreline')
    for a,b in [((-34,-35),(34,-35)),((-34,-13),(34,-13)),((-30,27),(15,49))]:
        point(w,*a); point(w,*b)
    w.press('Dimension')
    dimension(w,(-12,-35),(-12,-13))
    w.expect('= 22 mm')
    dimension(w,(-12,-35),(-8,38))
    w.expect('Angle 1 =')
    key(w,'Escape')
    w.press('Line')
    point(w,-65,32)
    w.press('Arc')
    point(w,-33,32)
    point(w,-49,43)
    key(w,'Escape')
    w.press('Dimension')
    dimension(w,(-49,43))
    w.expect('Radius 1 =')
    w.frame('all-pick-types')
    key(w,'Escape')
    w.press('Finish Sketch')
    save(w,picks)
print('ok  diameter, point-to-point, parallel distance, angle and radius',flush=True)

bracket = out/'bracket.solid'
fixture(bracket,angle_bracket(80,'Bracket stock'),5)
bounds=((0,0,-40),(60,60,40))
with opened(bracket,'bracket') as w:
    selected(w,'Bracket stock')
    equal_volume(w,54720)
    w.press('Front')
    w.click(*screen(w,bounds,(3,30,40),'Front'))
    w.expect('Selected: 1 face')
    w.press('Plane')
    w.expect('Created Plane 1 from ')
    w.enter(2,'-10 mm')
    w.field(5,'30')
    w.press('Front')
    w.click(*screen(w,bounds,(3,30,40),'Front'))
    w.expect('Selected: 1 face')
    w.press('Back')
    shift_click(w,screen(w,bounds,(3,30,-40),'Back'))
    w.expect('Selected: 2 faces')
    w.press('Plane')
    w.expect('Created Plane 2 midway between ')
    w.press('Front')
    w.click(*screen(w,bounds,(30,73.2,30),'Front'))
    w.expect('text_field ="Plane 1"')
    w.press('Sketch on Face')
    w.expect('Finish Sketch')
    for p in [(6,6,30),(36,6,30),(6,36,30),(6,6,30)]:
        w.click(*screen(w,bounds,p,'Front',30))
    w.press('Finish Sketch')
    w.expect('1 closed outline')
    w.press('Extrude')
    w.expect('button "Union 1"')
    selected(w,'Extrude 1')
    w.enter(1,'6')
    w.field(1,'6')
    toggle(w,'Both sides')
    w.expect('check_box "Both sides" on')
    shift_row(w,'Plane 2')
    w.press('Mirror')
    w.expect('button "Mirror 1"')
    equal_volume(w,60120)
    selected(w,'Bracket stock')
    w.enter(1,'120')
    selected(w,'Mirror 1')
    equal_volume(w,87480)
    selected(w,'Plane 1')
    w.field(5,'50')
    w.press('Iso')
    w.frame('mirrored-gussets')
    save(w,bracket)
    mirror=json.loads(bracket.read_text())['items'][-1]['mirror']
    assert mirror['whole_body'] is False,mirror
with opened(bracket,'bracket-reopened') as w:
    selected(w,'Mirror 1')
    equal_volume(w,87480)
print('ok  mirrored gusset feature stays 10 mm from the lengthened ends',flush=True)

plate = out/'row.solid'
fixture(plate,[box(1,'Plate',(0,0,0),(120,10,50))],10)
stock=((-60,-5,-25),(60,5,25))
with opened(plate,'row') as w:
    selected(w,'Plate')
    equal_volume(w,60000)
    w.press('Top')
    w.click(*screen(w,stock,(-14,5,8),'Top'))
    w.expect('Selected: 1 face')
    w.press('Sketch on Face')
    w.expect('Pick a support edge or face')
    w.press('Circle')
    w.click(*screen(w,stock,(-30,5,0),'Top',5))
    w.enter(0,'10')
    w.expect('Outline added: 1 coincident')
    w.press('Dimension')
    shift_click(w,screen(w,stock,(-60,5,5),'Top',5))
    w.expect('Dimension: click a sketch point')
    w.click(*screen(w,stock,(-30,5,0),'Top',5))
    w.expect('Distance Point 1 to Line 2 = 30 mm. Type its value')
    w.click(*screen(w,stock,(0,5,0),'Top',5))
    w.expect('Dimension: click another point')
    w.click(*screen(w,stock,(60,5,5),'Top',5))
    w.expect('Added Distance Origin')
    key(w,'Escape')
    w.press('Finish Sketch')
    w.press('Extrude')
    selected(w,'Union 1')
    equal_volume(w,60000+math.pi*250)
    w.press('Top')
    w.click(*screen(w,stock,(-30,15,0),'Top'))
    w.expect('Selected: 1 face')
    shift_click(w,screen(w,stock,(20,5,25),'Top'))
    w.expect('Selected: 1 edge')
    w.press('Linear Pattern')
    w.expect('button "Linear Pattern 1"')
    w.field(1,'Edge')
    w.enter(2,'15')
    w.enter(3,'5')
    equal_volume(w,60000+5*math.pi*250)
    w.press('Iso')
    w.frame('five-bosses')
    save(w,plate)
with opened(plate,'row-reopened') as w:
    selected(w,'Linear Pattern 1')
    equal_volume(w,60000+5*math.pi*250)
print('ok  support distance and five bosses selected from a face and a named edge',flush=True)
PY
demo_passed
