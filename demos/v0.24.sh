#!/bin/sh
# Reference planes and the designer’s bracket, checked on the hidden GPU window.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.24.XXXXXX")}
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

def make_triangle(w, bounds):
    for point in [(6,6,30),(36,6,30),(6,36,30),(6,6,30)]:
        w.click(*screen(w,bounds,point,'Front',30))
    w.press('Finish Sketch')
    w.expect('1 closed outline')

bracket = out/'bracket.solid'
fixture(bracket,angle_bracket(80,'Bracket stock'),5)
bounds=((0,0,-40),(60,60,40))
with opened(bracket,'bracket') as w:
    selected(w,'Bracket stock')
    equal_volume(w,54720)
    w.press('Front')
    w.click(*screen(w,bounds,(3,30,40),'Front'))
    w.expect('Picked: 1 face')
    w.press('Plane')
    w.expect('Created Plane 1 from ')
    w.field(1,'Picked face')
    w.enter(2,'-10 mm')
    w.field(2,'-10')
    w.field(5,'30')
    w.press('Iso')
    w.frame('offset-plane')
    w.press('Front')
    w.click(*screen(w,bounds,(3,30,40),'Front'))
    w.expect('Picked: 1 face')
    w.press('Back')
    shift_click(w,screen(w,bounds,(3,30,-40),'Back'))
    w.expect('Picked: 2 faces')
    w.press('Plane')
    w.expect('Created Plane 2 midway between ')
    w.field(1,'Midway between faces')
    w.field(5,'0')
    w.press('Front')
    w.click(*screen(w,bounds,(30,73.2,30),'Front'))
    w.expect('text_field ="Plane 1"')
    w.press('Sketch on Face')
    w.expect('Finish Sketch')
    w.expect('Pick a support edge or face')
    w.frame('sketch-frame')
    make_triangle(w,bounds)
    w.press('Extrude')
    w.expect('button "Union 1"')
    selected(w,'Extrude 1')
    w.enter(1,'6')
    w.field(1,'6')
    w.rc('ui','act','q=role=check_box name="Both sides"','toggle','wait=1')
    w.expect('check_box "Both sides" on')
    selected(w,'Union 1')
    equal_volume(w,57420)
    shift_row(w,'Plane 2')
    w.press('Mirror')
    w.expect('button "Mirror 1"')
    w.field(1,'Plane 2')
    equal_volume(w,60120)
    selected(w,'Bracket stock')
    w.enter(1,'120')
    selected(w,'Mirror 1')
    equal_volume(w,87480)
    selected(w,'Plane 1')
    w.field(5,'50')
    w.press('Iso')
    w.frame('both-gussets')
    w.press('Section')
    w.press('On Face')
    w.expect('Section on Plane 1')
    w.field(0,'Plane 1')
    w.field(1,'50')
    w.frame('section-on-plane')
    w.press('Section')
    w.press('Undo')
    selected(w,'Mirror 1')
    equal_volume(w,60120)
    w.press('Redo')
    selected(w,'Mirror 1')
    equal_volume(w,87480)
    w.press('Save')
    w.expect('Saved ')
    saved=json.loads(bracket.read_bytes())
    assert saved['version']==41
    assert any(i.get('sketch',{}).get('part_curves') for i in saved['items'])
with opened(bracket,'bracket-reopen') as w:
    selected(w,'Mirror 1')
    equal_volume(w,87480)
    w.field(1,'Plane 2')
    selected(w,'Plane 1')
    w.field(5,'50')
print('ok   offset and midway planes, joined gusset and mirror, longer bracket, Section and reopen',flush=True)

base=out/'base.solid'
fixture(base,[],10)
with opened(base,'base') as w:
    w.press('Plane')
    w.expect('Plane: click a flat face')
    w.press('Plane from Top')
    w.expect('Created Plane 1 from Top')
    w.enter(2,'20')
    w.field(2,'20')
    w.field(4,'20')
    w.press('Sketch on Face')
    w.expect('Finish Sketch')
    w.press('Rectangle')
    x,y,width,height=w.canvas()
    w.click(x+width//2-45,y+height//2-40)
    w.click(x+width//2+45,y+height//2+40)
    w.press('Finish Sketch')
    w.expect('1 closed outline')
    w.press('Extrude')
    selected(w,'Extrude 1')
    v=w.volume()
    assert v>0
    w.expect(', 25,')
    w.press('Save')
    w.expect('Saved ')
    assert json.loads(base.read_bytes())['version']==19
with opened(base,'base-reopen') as w:
    selected(w,'Extrude 1')
    equal_volume(w,v)
    w.expect(', 25,')
print('ok   Top plus 20 mm gives a separate part that reopens at that height',flush=True)

repair=out/'repair.solid'
fixture(repair,[box(1,'Old stock',(0,10,0),(40,20,30)),box(2,'New stock',(60,10,0),(40,20,30))],1)
bounds=((-20,0,-15),(80,20,15))
with opened(repair,'repair') as w:
    selected(w,'Old stock')
    equal_volume(w,24000)
    w.press('Top')
    w.click(*screen(w,bounds,(0,20,0),'Top'))
    w.expect('Picked: 1 face')
    w.press('Plane')
    w.expect('Created Plane 1 from the top of Old stock')
    w.field(4,'20')
    selected(w,'Old stock')
    w.press('Delete')
    # v0.34: Delete names the Plane built on the stock's face; the stock alone goes and the Plane fails.
    w.press('Delete Old stock only')
    w.expect('Plane 1 (failed)')
    w.press('Plane 1 (failed)')
    w.expect('the top of Old stock (removed) is gone.')
    w.press('Use Pick')
    w.expect('Pick the replacement')
    w.press('Top')
    w.click(*screen(w,((40,0,-15),(80,20,15)),(60,20,0),'Top'))
    w.expect('Picked: 1 face')
    w.press('Use Pick')
    w.expect('Updated Plane 1 from the top of New stock')
    w.field(4,'20')
    w.frame('repaired-plane')
print('ok   a deleted face is named, and Use Pick repairs the plane',flush=True)
print('PASS')
PY
demo_passed
