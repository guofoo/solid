#!/bin/sh
# v0.33 "Command first" on the hidden window. Draw the outline with each click, make
# and edit a sketch grid, cut it through a plate, then make a Mid Plane boss and drill it.
#
#   demos/v0.33.sh [output-folder]
#
# Needs a release build: cargo build --release --offline -p solid -p solid-remote-client
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.33.XXXXXX")}
mkdir -p "$out"
SOLID_DATA_DIR=$(mktemp -d "$(cd "$out" && pwd)/data.XXXXXX")
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX")
export SOLID_DATA_DIR SOLID_LOCK_DIR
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
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x900@1')

def wait(read, accept, description):
    deadline = time.monotonic() + HANG_SECONDS
    while True:
        value = read()
        if accept(value):
            return value
        if time.monotonic() >= deadline:
            raise AssertionError(f'{description}: {value}')
        time.sleep(.06)

class Window:
    def remote(self, *args):
        return subprocess.run([remote, str(self.process.pid), *args], text=True, capture_output=True, timeout=HANG_SECONDS)

    def rc(self, *args):
        result = self.remote(*args)
        result.check_returncode()
        assert 'Refused' not in result.stdout, (args, result.stdout)
        return result.stdout

    def ui(self):
        return self.rc('ui')

    def expect(self, text):
        return wait(self.ui, lambda tree: text in tree, text)

    def press(self, name, role='button', action='press'):
        self.expect(f'{role} "{name}"')
        assert 'handled:' in self.rc('ui', 'act', f'q=role={role} name="{name}"', action, 'wait=1'), name

    def key(self, name):
        self.rc('key', f'c={name}', 'wait=1')

    def select(self, name):
        self.press(name)
        self.expect(f'text_field ="{name}"')

    def choice(self, button, entry):
        self.press(button)
        self.press(entry, 'menu_item')

    def field(self, index, text, enter=False):
        node = self.rc('ui', 'find', 'role=text_field', f'nth={index}')
        match = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
        assert match, node
        assert 'handled:' in self.rc('ui', 'type', f'node={match[1]}', f't={text}', 'from=0', f'to={len(match[2] or "")}')
        if enter:
            self.key('ReturnKey')

    def point(self, u, v):
        # Coordinates in the 200 mm field of a new sketch, or the same screen
        # offsets in model view, where this is used for a face click.
        node = self.rc('ui', 'find', 'role=canvas')
        x, y, width, height = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
        scale = min(width, height) / 200
        at = (f'x={round(x + width/2 + u*scale)}', f'y={round(y + height/2 - v*scale)}')
        for kind in ('move', 'click'):
            self.rc('mouse', f'k={kind}', *at, 'wait=1')

    def line(self, a, b):
        self.press('Line')
        self.point(*a)
        self.point(*b)
        self.key('Escape')

    def frame(self, name):
        path = out / (name + '.png')
        self.rc('grab', f'out={path}')
        assert path.stat().st_size > 1000

    def save(self):
        self.press('Save')
        self.expect('Saved ' + str(self.path))
        return json.loads(self.path.read_text())

    def volume(self, volume):
        def exact_at_volume(tree):
            found = re.search(r'mm, volume ([0-9.]+) mm3', tree)
            return found and abs(float(found[1]) - volume) < .002 and 'checking exact geometry' not in tree
        wait(self.ui, exact_at_volume, f'exact volume {volume} mm3')

@contextlib.contextmanager
def opened(label, items=()):
    window = Window()
    window.path = out / (label + '.solid')
    window.path.write_text(json.dumps(dict(format='solid-document', version=10, units='mm',
                                           next_id=len(items)+1, items=list(items))))
    with (out / (label + '.log')).open('w') as sink:
        window.process = subprocess.Popen([app, '--remote', window.path], env=env, stdout=sink, stderr=sink)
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
            assert window.process.poll() == 0, label

def item(i, name, position=(0, 0, 0), **geometry):
    return dict(id=i, name=name, position=position, rotation=(0, 0, 0),
                color=(138, 160, 186), visible=True, **geometry)

def sketch_from(saved):
    return next(i['sketch'] for i in saved['items'] if 'sketch' in i)

# N-307. The pointer stays at the second corner. A layout change after
# Save used to reissue the hover cue, erasing the receipt on the next draw.
for tool, count in [('Line', 0), ('Path', 1)]:
    with opened('save-' + tool) as w:
        w.press('Sketch Front')
        w.press(tool)
        w.point(-22, 10)
        w.point(22, 10)
        w.expect('2 corners')
        w.rc('key', 'c=KeyS', 'logo=1', 'wait=1')
        saved = wait(lambda: json.loads(w.path.read_text()), lambda d: d['items'], 'the saved sketch')
        assert len(sketch_from(saved)['curves']) == count, (tool, saved)
        wait(w.ui, lambda tree: 'Saving ...' not in tree, 'the file worker reply')
        w.frame('after-save-' + tool)
        bar = [line for line in w.ui().splitlines() if 'static_text' in line and ' 11,' in line]
        receipt = 'Saved ' + str(w.path)
        expected = (receipt + '. The unfinished outline was not saved' if tool == 'Line'
                    else 'Path added: 1 horizontal. ' + receipt)
        assert any(expected in line for line in bar), (tool, expected, bar)
        print('ok  Save with the pointer on the last corner of', tool, flush=True)

# One press, four R8 corners. Then trim the inside piece of the circle and of the wall.
with opened('fillet-trim-parallel') as w:
    w.press('Sketch Front')
    w.press('Rectangle')
    w.point(-48, -32)
    w.point(48, 32)
    w.expect('1 closed outline')
    w.press('Sketch Fillet')
    w.expect('Pick a corner to round it')
    w.field(0, '8')
    for at in [(-48, -32), (48, -32), (48, 32), (-48, 32)]:
        w.point(*at)
        w.expect('Corner rounded at 8 mm')
    w.key('Escape')
    rounded = sketch_from(w.save())
    assert sum(c['type'] == 'arc' for c in rounded['curves']) == 4
    assert [c['value'] for c in rounded['constraints'] if c['type'] == 'radius'] == [8.] * 4
    w.frame('four-rounded-corners')

    w.press('Circle')
    w.point(48, 0)
    w.field(0, '24', enter=True)
    w.expect('Two outlines overlap')
    w.press('Trim')
    w.point(36, 0)
    w.expect('Trimmed Circle ')
    w.frame('first-trim-click')
    w.point(48, 0)
    w.expect('1 closed outline, area')
    w.frame('two-click-trim')
    w.key('Escape')

    w.line((-72, 45), (-42, 69))
    w.line((-25, 46), (13, 65))
    w.press('Parallel')
    w.expect('Click the first of two lines')
    w.point(-57, 57)
    w.expect('Click the second line to add the relation')
    assert 'Parallel added' not in w.ui()
    w.point(-6, 55.5)
    w.expect('Parallel added')
    w.expect('Click the first of two lines')
    w.key('Escape')
    saved = sketch_from(w.save())
    assert sum(c['type'] == 'parallel' for c in saved['constraints']) == 1
    [outline] = saved['outlines']
    arcs = {c['id'] for c in saved['curves'] if c['type'] == 'arc'}
    assert len(arcs.intersection(outline['curves'])) == 5
    print('ok  four corners, two trim clicks, one Parallel pair', flush=True)

# A plate and an empty Top sketch on its upper face. One circle becomes a 5 x 4
# row and then a 6 x 4 row, and the cut removes exactly those 24 circles.
plate = item(1, 'Plate', position=(0, 5, 0), shape=dict(type='box', width=100., height=10., depth=60.))
layout = item(2, 'Sketch 1', position=(0, 10, 0),
              sketch=dict(plane='xz', next_ids=[1, 1, 1], points=[], curves=[], constraints=[], outlines=[]))
with opened('vent-grid', (plate, layout)) as w:
    w.press('Sketch 1')
    w.press('Edit Sketch')
    w.press('Circle')
    w.point(-36, -18)
    w.field(0, '5', enter=True)
    w.expect('1 closed outline')
    w.press('Sketch Row')
    w.expect('Pick curves to copy')
    w.field(0, '5')
    w.field(1, '12')
    w.press('Second direction', 'check_box', 'toggle')
    w.field(3, '4')
    w.field(4, '12')
    w.point(-33.5, -18)
    w.press('Apply Row')
    w.expect('20 closed outlines')
    w.frame('grid-five-by-four')
    w.point(-33.5, -18)
    w.expect('Edit Sketch Row')
    w.field(0, '6')
    w.press('Apply Row')
    w.expect('24 closed outlines')
    w.frame('grid-six-by-four')
    w.press('Finish Sketch')
    w.press('Extrude Cut')
    w.expect('button "Cut 1"')
    w.select('Cut 1')
    w.choice('Choose end', 'Through All')
    w.expect('End set to Through All')
    w.volume(60000. - 24 * math.pi * 2.5**2 * 10)
    saved = w.save()
    assert len(sketch_from(saved)['outlines']) == 24
    w.frame('vents-through-plate')
    print('ok  5 x 4 became 6 x 4 in one row, all 24 cut Through All', flush=True)

with opened('boss-hole-mirror') as w:
    w.press('Sketch Top')
    w.press('Rectangle')
    w.point(-40, -28)
    w.point(40, 28)
    w.press('Finish Sketch')
    w.press('Extrude')
    w.select('Extrude 1')
    w.choice('Choose end', 'Mid Plane')
    w.expect('End set to Mid Plane')
    w.expect('check_box "Both sides" on')
    w.press('Top')
    w.frame('boss-mid-plane')
    saved = w.save()
    depth = next(i['extrude']['height'] for i in saved['items'] if 'extrude' in i)
    w.key('Escape')
    w.expect('Nothing selected')
    w.press('Hole')
    w.expect('Click a flat or cylindrical face to drill there, or pick a sketch with points')
    w.point(12, 9)
    w.expect('Created Hole 1')
    w.select('Hole 1')
    w.volume((80 * 56 - math.pi * 2.5**2) * depth)
    hole = next(i['hole'] for i in w.save()['items'] if 'hole' in i)
    assert abs(hole['at']['point'][0]) > 1 and abs(hole['at']['point'][2]) > 1
    w.frame('hole-at-the-click')
    w.key('Escape')
    w.expect('Hole tool closed. Click a part or sketch to select it.')
    w.key('Escape')
    w.expect('Nothing selected')
    w.press('Mirror')
    w.expect('Pick the body or feature to mirror, then a plane or flat face')
    w.press('Hole 1')
    w.expect('Pick a reference plane or flat face to mirror across')
    w.frame('mirror-awaiting-plane')
    w.key('Escape')
    assert 'button "Mirror 1"' not in w.ui()
    print('ok  Mid Plane boss, Hole at the click, Mirror asks for seed and plane', flush=True)
PY
demo_passed
