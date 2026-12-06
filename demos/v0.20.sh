#!/bin/sh
# Measure and mirror, checked on the hidden GPU window. Usage: demos/v0.20.sh [output-folder]
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.20.XXXXXX")}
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
import struct
import subprocess
import sys
import time
import zlib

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

def png(path):
    data = path.read_bytes()
    pos, parts = 8, []
    while pos < len(data):
        count, tag = struct.unpack_from('>I4s', data, pos)
        chunk = data[pos+8:pos+8+count]
        if tag == b'IHDR':
            w, h, depth, color, _, _, interlace = struct.unpack('>IIBBBBB', chunk)
        if tag == b'IDAT':
            parts.append(chunk)
        pos += count + 12
    assert depth == 8 and color in (2, 6) and not interlace
    channels = 4 if color == 6 else 3
    stride = w * channels
    raw = zlib.decompress(b''.join(parts))
    previous = bytearray(stride)
    rows = []
    for y in range(h):
        start = y * (stride + 1)
        kind = raw[start]
        row = bytearray(raw[start+1:start+stride+1])
        if kind:
            for x in range(stride):
                a = row[x-channels] if x >= channels else 0
                b = previous[x]
                c = previous[x-channels] if x >= channels else 0
                if kind == 4:
                    p = a + b - c
                    sample = min((a, b, c), key=lambda value: abs(value-p))
                else:
                    sample = (a, b, (a+b)//2)[kind-1]
                row[x] = (row[x] + sample) & 255
        rows.append(row)
        previous = row
    return rows, channels

def stock(pixel):
    r, g, b = pixel
    return r-g >= 28 and r-b >= 18

def box(i, name, pos, dims):
    return item(i, name, pos, shape=dict(type='box', width=dims[0], height=dims[1], depth=dims[2]))

def hole(i, source, point, diameter, normal=(0, 1, 0)):
    return item(i, f'Hole {i if i < 4 else 1}', hole=dict(source=source, diameter=diameter, depth=None,
                at=dict(point=point, normal=normal)), suppressed=False)

def equal_volume(w, value):
    measured = wait(w.volume, lambda v: abs(v-value) < .002, f'exact volume {value}')
    assert abs(measured-value) < .002

def screen(w, bounds, point, view):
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
    k = height/(2*scale*distance)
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

mirror = out / 'mirror.solid'
fixture(mirror,angle_bracket(40,'Bracket half'),5)
with opened(mirror,'mirror') as w:
    w.expect('"Opened mirror.solid"')
    w.press('Bracket half')
    equal_volume(w,27360)
    w.press('Front')
    w.click(*screen(w,((0,0,-20),(60,60,20)),(3,30,20),'Front'))
    w.expect('Selected: 1 face')
    w.press('Mirror')
    w.expect('button "Mirror 1"')
    w.field(1,'Picked face')
    equal_volume(w,54720)
    w.expect('centre (17.211, 17.211, 20)')
    w.press('Bracket half')
    w.expect('Bracket half position in Part 1 (mm)')
    w.enter(1,'60')
    w.press('Mirror 1')
    equal_volume(w,82080)
    w.expect('centre (17.211, 17.211, 30)')
    w.press('Iso')
    w.frame('mirror-after')
    w.scroll_panel()
    # Name, Plane, Offset, three position fields and three rotation fields.
    w.enter(9,'7.85')
    w.field(9,'7.85')
    w.expect('Mass 644.328 g')
    w.rc('mouse','k=scroll','x=1210','y=700','dy=-560','wait=1')
    w.frame('mirror-mass')
    w.press('Save')
    w.expect('Saved ')
    assert json.loads(mirror.read_bytes())['version']==18
with opened(mirror,'mirror-reopen') as w:
    w.expect('"Opened mirror.solid"')
    w.press('Mirror 1')
    equal_volume(w,82080)
    w.expect('Mass 644.328 g')
    w.field(1,'Picked face')
    w.enter(1,'Right')
    w.field(1,'Right')
    w.press('Undo')
    w.field(1,'Picked face')
    equal_volume(w,82080)
print('ok   face mirror follows the longer half, body mode, density and mass survive reopening',flush=True)

row = out/'axis-row.solid'
fixture(row,[
    box(1,'Plate',(0,5,0),(110,10,90)),
    item(2,'Cylinder 1',(12,14,5),shape=dict(type='cylinder',radius=8,height=10)),
    item(3,'Union 1',combine=dict(mode='union',inputs=[1,2])),
    hole(4,3,(32,10,5),4),
],4)
bounds=((-55,0,-45),(55,19,45))
volume=99000+(9*64-6*40)*math.pi
def select_six_bores(w):
    # A change to the seed or a newly opened file can still be rebuilding.
    def select():
        tree = w.ui()
        for name in ['Circular Pattern 1 (6 of 6 cut)', 'Circular Pattern 1']:
            if f'button "{name}"' in tree:
                reply = w.remote('ui','act',f'q=role=button name="{name}"','press','wait=1')
                return reply.returncode == 0 and 'handled:' in reply.stdout
        return False
    wait(select, bool, 'select the circular Hole row')
    w.expect('6 of 6 holes cut')

with opened(row,'axis-row') as w:
    w.expect('"Opened axis-row.solid"')
    w.press('Hole 1')
    equal_volume(w,99000+(9*64-40)*math.pi)
    w.press('Iso')
    w.click(*screen(w,bounds,(12+8/math.sqrt(2),14,5+8/math.sqrt(2)),'Iso'))
    w.expect('Selected: 1 face')
    w.press('Circular Pattern')
    w.expect('button "Circular Pattern 1 (6 of 6 cut)"')
    w.field(1,'the axis of the wall of Cylinder 1')
    assert 'check_box "Whole body" off' in w.ui(), w.ui()
    equal_volume(w,volume)
    def prove_bores(w,x,label):
        w.rc('key','c=Escape','wait=1')
        w.press('Top')
        rows,channels=png(w.frame(label))
        def filled(point):
            u,v=screen(w,bounds,point,'Top')
            return stock(rows[v][u*channels:u*channels+3])
        for i in range(6):
            a=i*math.tau/6
            u=x+(32-x)*math.cos(a)
            v=5+(32-x)*math.sin(a)
            assert not filled((u,10,v)), (label,i,'missing bore')
            assert filled((u+3.5,10,v)), (label,i,'no stock beside bore')
    prove_bores(w,12,'row-before')
    w.press('Cylinder 1')
    w.enter(3,'16')
    select_six_bores(w)
    w.expect('Part 1 position (mm)')
    equal_volume(w,volume)
    prove_bores(w,16,'row-after')
    w.press('Save')
    w.expect('Saved ')
    assert json.loads(row.read_bytes())['version']==18
with opened(row,'row-reopen') as w:
    w.expect('"Opened axis-row.solid"')
    select_six_bores(w)
    equal_volume(w,volume)
    prove_bores(w,16,'row-reopened')
    select_six_bores(w)
    w.enter(1,'Y')
    w.field(1,'Y')
    w.press('Undo')
    w.field(1,'the axis of the wall of Cylinder 1')
    equal_volume(w,volume)
print('ok   Hole repeats as a feature, six bores follow the moved boss axis and reopen',flush=True)

# An axis question must leave the geometry under the pointer where Select put it.
bushing = json.loads((root/'docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid').read_text())
bushing['items'].pop()
bushing['next_id'] = 8
path = out/'pick-rim.solid'
path.write_text(json.dumps(bushing))
with opened(path, 'pick-rim') as w:
    w.press('Hole 1')
    equal_volume(w, 43598.393)
    w.press('Iso')
    w.press('Fit')
    w.click(650, 350)
    w.expect('Revolve 1 edge (Line 4 / Line 5)')
    w.press('Hole 1')
    view = w.canvas()
    w.press('Circular Pattern')
    w.expect('button "Cancel Circular Pattern"')
    assert w.canvas() == view, 'asking for an axis moved the bushing under the pointer'
    w.click(650, 350)
    w.expect('button "Circular Pattern 1 (6 of 6 cut)"')
    equal_volume(w, 42229.9156)
    w.expect('text_field ="the axis of Revolve 1 edge (Line 4')
    w.press('Save')
    saved = wait(lambda: json.loads(path.read_text())['items'][-1],
                 lambda item: 'pattern' in item, 'saved Circular Pattern on the rim')
    name = saved['pick_names'][0]
    assert name['description'] == 'Revolve 1 edge (Line 4 / Line 5)', name
print('ok   Select and Circular Pattern take the same bushing rim at the same point', flush=True)

bracket=out/'measured-bracket.solid'
left=hole(3,2,(6,45,-20),7,(1,0,0))
right=hole(4,3,(6,45,20),7,(1,0,0))
left['name']='Hole 1'
right['name']='Hole 2'
fixture(bracket,angle_bracket(80,'Bracket wall')+[left,right],5)
bounds=((0,0,-40),(60,60,40))
with opened(bracket,'measured-bracket') as w:
    w.expect('"Opened measured-bracket.solid"')
    w.press('Hole 2')
    equal_volume(w,684*80-2*math.pi*3.5**2*6)
    w.press('Measure')
    def at(view,point):
        w.click(*screen(w,bounds,point,view))
    w.press('Right')
    at('Right',(6,48.5,-20))
    w.expect('diameter 7 mm')
    w.frame('diameter')
    w.rc('key','c=Escape','wait=1')
    w.press('Iso')
    def axis(z):
        r=3.5/math.sqrt(2)
        at('Iso',(3.5,45-r,z-r))
        w.expect(f'Axis of Hole {1 if z<0 else 2}: diameter 7 mm')
    for z, end_view in [(-20,'Back'),(20,'Front')]:
        axis(z)
        at('Iso',(6,60,0))
        w.expect(': 15 mm')
        if z < 0:
            w.frame('hole-top-offset')
        w.rc('key','c=Escape','wait=1')
        axis(z)
        w.press(end_view)
        at(end_view,(3,45,-40 if z<0 else 40))
        w.expect(': 20 mm')
        w.frame(f'hole-{end_view.lower()}-offset')
        w.rc('key','c=Escape','wait=1')
        w.press('Iso')
    axis(-20)
    r=3.5/math.sqrt(2)
    at('Iso',(3.5,45-r,20-r))
    w.expect('Axis of Hole 1 to Axis of Hole 2: 40 mm')
    pixels, channels = png(w.frame('axis-spacing'))
    u, v = screen(w,bounds,(3.5,45,0),'Iso')
    neighbourhood = (pixels[y][x*channels:x*channels+3]
                      for x in range(u-8,u+9) for y in range(v-8,v+9))
    assert any(r > 150 and r-g > 80 and b-g > 60 for r,g,b in neighbourhood), 'missing axis spacing guide'
print('ok   bracket bores read 7 mm, 15 mm to the top and 20 mm to each end',flush=True)
PY
demo_passed
