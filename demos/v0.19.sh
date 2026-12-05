#!/bin/sh
# Everyday, checked on the hidden GPU window. Usage: demos/v0.19.sh [output-folder]
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.19.XXXXXX")}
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

    def toggle_visibility(self, row):
        node = self.rc('ui', 'find', 'role=check_box', f'nth={row}')
        match = re.search(r'#([a-f0-9]+) check_box', node)
        assert match, node
        assert 'handled:' in self.rc('ui', 'act', f'node={match[1]}', 'toggle', 'wait=1')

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

def coloured_pixels(frame, canvas):
    rows, channels = png(frame)
    x, y, w, h = canvas
    matches = set()
    for y in range(y, y+h):
        row = rows[y]
        for u in range(x, x+w):
            k = channels * u
            if stock(row[k:k+3]):
                matches.add((u, y))
    return matches

for axis, opposites in enumerate((('Right', 'Left'), ('Top', 'Bottom'), ('Front', 'Back'))):
    path = out / f'elevation-{axis}.solid'
    box = dict(type='box', width=40, height=32, depth=28)
    fixture(path, [item(i, f'Block {i}', tuple(100 + (offset if j == axis else 0) for j in range(3)), shape=box)
                   for i, offset in [(1, -36), (2, 36)]], 1)
    with opened(path, f'elevation-{axis}') as w:
        for view in opposites:
            w.press('Block 2')
            w.volume()
            w.rc('key', 'c=Escape', 'wait=1')
            w.press(view)
            w.expect(f'"{view} view"')
            view_box = w.canvas()
            def compare(mode):
                w.toggle_visibility(0)
                w.expect('"Hidden Part 1"')
                back = coloured_pixels(w.frame(f'{view}-{mode}-second'), view_box)
                w.toggle_visibility(0)
                w.toggle_visibility(1)
                w.expect('"Hidden Part 2"')
                front = coloured_pixels(w.frame(f'{view}-{mode}-first'), view_box)
                w.toggle_visibility(1)
                assert min(len(front), len(back)) > 3000, (view, mode, len(front), len(back))
                return len(front ^ back) / len(front | back)
            assert compare('parallel') == 0, view
            if view == 'Front':
                w.press('Perspective')
                w.expect('"Perspective view"')
                assert compare('perspective') > .25, 'perspective should separate the front and back outlines'
                w.press('Perspective')
                w.expect('"Parallel view"')
                assert compare('restored') == 0
            print(f'ok   {view}: different-depth edges coincide in the frame', flush=True)

# A second solid entirely behind a cover must contribute no canvas pixels.
def canvas_pixels(w, label):
    x, y, width, height = w.canvas()
    rows, channels = png(w.frame(label))
    return b''.join(row[x*channels:(x+width)*channels] for row in rows[y:y+height])

for cover_first in (True, False):
    path = out / f'covered-{cover_first}.solid'
    cover = item(1, 'Cover', shape=dict(type='box', width=50, height=40, depth=2))
    rear = item(2, 'Behind', position=(0,0,-5), shape=dict(type='box', width=24, height=18, depth=1))
    fixture(path, [cover,rear] if cover_first else [rear,cover], 1)
    with opened(path, path.stem) as w:
        w.press('Behind')
        w.volume()
        w.rc('key','c=Escape','wait=1')
        w.press('Front')
        w.press('Fit')
        for projection in ('parallel','perspective'):
            if projection == 'perspective':
                w.press('Perspective')
            x,y,width,height = w.canvas()
            def wheel(amount):
                w.rc('mouse','k=scroll',f'x={x+width//2}',f'y={y+height//2}',f'dy={amount}','wait=1')
            for stage in ('fitted','far','returned'):
                if stage == 'far': wheel(2500)
                if stage == 'returned': wheel(-2500)
                label = f'{path.stem}-{projection}-{stage}'
                both = canvas_pixels(w,label+'-both')
                w.toggle_visibility(int(cover_first))
                w.expect(f'"Hidden Part {2 if cover_first else 1}"')
                alone = canvas_pixels(w,label+'-alone')
                assert both == alone, f'{label}: hidden body changed {sum(a!=b for a,b in zip(both,alone))} canvas channels'
                w.toggle_visibility(int(cover_first))
            if projection == 'parallel':
                edged = canvas_pixels(w,label+'-edged')
                w.press('Shaded')
                shaded = canvas_pixels(w,label+'-shaded')
                assert sum(a!=b for a,b in zip(edged,shaded)) > 500, 'missing visible cover edges'
                w.press('Shaded Edges')
        print(f'ok   complete occlusion at both zooms and projections, cover first={cover_first}',flush=True)

path = out / 'everyday.solid'
path.unlink(missing_ok=True)
with opened(path, 'fields') as original:
    original.expect('"Ready"')
    original.press('Box')
    original.expect('"Added Box 1"')
    original.enter(1, '1in')
    original.field(1, '25.4')
    original.enter(2, '20+5')
    original.field(2, '25')
    original.enter(8, '90deg')
    original.field(8, '90')
    original.enter(3, '12mn')
    original.expect("'12mn': mn is not a unit")
    original.field(3, '30')
    original.press('Save')
    original.expect('Saved ')
    saved = json.loads(path.read_bytes())['items'][0]
    assert saved['rotation'][1] == 90 and saved['shape']['width'] == 25.4 and saved['shape']['height'] == 25
    print('ok   lengths, degrees, and the offending suffix on refusal', flush=True)
    for button in ('Cancel', 'Open Anyway'):
        with opened(path, button.lower().replace(' ', '-')) as other:
            other.expect('everyday.solid is already open in another copy of Solid')
            tree = other.ui()
            assert 'button "Box 1"' not in tree and 'text_field' not in tree, tree
            other.frame('already-open')
            other.press(button)
            other.expect('"Open cancelled"' if button == 'Cancel' else '"Opened everyday.solid"')
            if button == 'Cancel':
                assert 'button "Box 1"' not in other.ui()
            else:
                other.press('Box 1')
                other.enter(1, '1in+2mm')
                other.field(1, '27.4')
                original.press('Box 1')
                original.enter(1, '2.5cm')
                original.field(1, '25')
                original.press('Save')
                original.expect('Saved ')
                other.press('Save')
                other.expect('changed on disk since this document was opened or saved')
                other.press('Reload')
                other.expect('Click Reload again to discard')
                assert json.loads(path.read_bytes())['items'][0]['shape']['width'] == 25
                other.press('Reload')
                other.expect('"Opened everyday.solid"')
                other.press('Box 1')
                other.field(1, '25')
                other.enter(1, '32')
                original.enter(1, '28')
                original.press('Save')
                original.expect('Saved ')
                other.press('Save')
                other.expect('changed on disk')
                other.press('Overwrite')
                other.expect('Saved ')
                assert json.loads(path.read_bytes())['items'][0]['shape']['width'] == 32
                original.press('Save')
                original.expect('changed on disk')
                original.press('Save Under Another Name')
                tree = original.expect('Enter a new filename')
                field = re.search(r'#([a-f0-9]+) text_field', tree.split('static_text "New filename"', 1)[1])
                assert field, tree
                assert 'handled:' in original.rc('ui', 'type', f'node={field[1]}', 't=recovered', 'from=0', 'to=0')
                original.press('Save Copy')
                original.expect('Saved ')
                assert json.loads((out / 'recovered.solid').read_bytes())['items'][0]['shape']['width'] == 28
                assert json.loads(path.read_bytes())['items'][0]['shape']['width'] == 32
                print('ok   Reload needs two presses, Overwrite and Save Copy preserve the chosen revisions', flush=True)
            print(f'ok   second copy chose {button}', flush=True)
with opened(path, 'reopened') as reopened:
    reopened.expect('"Opened everyday.solid"')

plate = out / 'slanted.solid'
points = [[40, -5], [40, 30], [-40, 30], [-40, -25]]
fixture(plate, [
    item(1, 'Sketch 1', sketch=dict(plane='xz', outlines=[
        dict(id=1, type='path', start=points[-1], segments=[dict(type='line', to=p) for p in points])])),
    item(2, 'Extrude 1', extrude=dict(sketch=1, height=10, both=False)),
    item(3, 'Hole 1', suppressed=False, hole=dict(source=2, diameter=4, depth=None,
         at=dict(point=[-25, 10, 10], normal=[0, 1, 0]))),
], 4)

def top_pixel(canvas, x, z):
    vx, vy, w, h = canvas
    t = math.tan(math.radians(16))
    half = min(math.atan(t*w/h), math.radians(16))
    distance = math.hypot(80, 10, 55) * .54 / math.sin(half)
    scale = h / (2*t*distance)
    return round(vx+w/2+x*scale), round(vy+h/2+(z+2.5)*scale)

with opened(plate, 'slanted') as w:
    w.expect('"Opened slanted.solid"')
    w.press('Hole 1')
    assert w.volume() > 35000
    w.press('Top')
    w.click(*top_pixel(w.canvas(), 0, 15))
    w.expect('Selected: 1 edge')
    w.press('Linear Pattern')
    w.expect('button "Linear Pattern 1 (3 of 3 cut)"')
    w.expect('static_text "Direction"')
    w.field(1, 'Edge')
    w.enter(2, '30/2')
    w.field(2, '15')
    w.enter(3, '2+2')
    w.field(3, '4')

    def check_row(rise, label):
        expected = (55 - rise/2) * 80 * 10 - math.pi * 2**2 * 10 * 4
        assert abs(w.volume() - expected) < .002, (w.volume(), expected)
        w.rc('key', 'c=Escape', 'wait=1')
        w.press('Top')
        canvas = w.canvas()
        rows, channels = png(w.frame(label))
        step = 15/math.hypot(80, rise)
        for i in range(4):
            x, z = -25 + i*step*80, 10 - i*step*rise
            u, v = top_pixel(canvas, x, z)
            ring_u, ring_v = top_pixel(canvas, x+3.5, z)
            assert not stock(rows[v][u*channels:u*channels+3]), (label, i, x, z)
            assert stock(rows[ring_v][ring_u*channels:ring_u*channels+3]), (label, i, 'stock beside bore')
    check_row(20, 'row-before')

    w.press('Sketch 1')
    w.press('Edit Sketch')
    w.press('Pick')
    w.click(*top_pixel(w.canvas(), 0, 15))
    tree = w.expect('Selected Line 1.')
    fields = re.findall(r' text_field(?: ="([^"]*)")? ', tree)
    path_field = next(i for i, value in enumerate(fields) if ';' in value)
    w.enter(path_field, '-40,-25; 40,19; 40,30; -40,30; -40,-25')
    w.expect('Updated outline')
    w.press('Finish Sketch')
    w.expect('button "Linear Pattern 1 (4 of 4 cut)"')
    w.press('Linear Pattern 1 (4 of 4 cut)')
    check_row(44, 'row-after')
    w.press('Save')
    w.expect('Saved ')
    saved = json.loads(plate.read_bytes())
    row = saved['items'][-1]
    assert row['pattern']['type'] == 'linear_edge' and row['pick_names'], row
    assert 'axis' not in row['pattern']
    print('ok   four bores, with changed positions on the frame after editing their named edge', flush=True)
    w.press('Linear Pattern 1 (4 of 4 cut)')
    w.enter(1, 'X')
    w.field(1, 'X')
    w.expect('static_text "Axis"')
# Moving a part far from zero must preserve its size in the frame as well as its pick.
reference = {}
for offset in (0,10**9,-10**9):
    path = out / f'placed-{offset}.solid'
    fixture(path,[item(1,'Block',position=(offset,0,0),shape=dict(type='box',width=40,height=20,depth=30))],1)
    with opened(path,path.stem) as w:
        w.press('Block')
        w.volume()
        w.rc('key','c=Escape','wait=1')
        for projection in ('parallel','perspective'):
            if projection == 'perspective': w.press('Perspective')
            for view in ('Front','Iso'):
                w.press(view)
                w.press('Fit')
                canvas = w.canvas()
                pixels = coloured_pixels(w.frame(f'placed-{offset}-{projection}-{view}'),canvas)
                assert len(pixels)>10000, (offset,projection,view,'missing body',len(pixels))
                key = (projection,view)
                if offset == 0: reference[key] = pixels
                else: assert len(reference[key]^pixels) < .01*len(pixels), (offset,key,'silhouette changed')
                if view == 'Front':
                    x,y,width,height = canvas
                    w.click(x+width//2,y+height//2)
                    w.expect('800 mm2')
                    w.rc('key','c=Escape','wait=1')
        print(f'ok   fitted and picked the box at X={offset} mm in both projections',flush=True)
PY
demo_passed
