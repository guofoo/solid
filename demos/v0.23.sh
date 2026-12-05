#!/bin/sh
# Check stocked extrusion ends on the release GPU window, after exact refinement.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.23.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 -I - "$root" "$out" <<'PY'
from contextlib import contextmanager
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

def wait(read, matches, label):
    end = time.monotonic() + HANG_SECONDS
    while time.monotonic() < end:
        value = read()
        if matches(value):
            return value
        time.sleep(.08)
    raise AssertionError(f'{label}\n{value}')

class Window:
    def remote(self, *args):
        return subprocess.run([remote, str(self.proc.pid), *args], text=True, capture_output=True, timeout=HANG_SECONDS)

    def rc(self, *args):
        result = self.remote(*args)
        result.check_returncode()
        return result.stdout

    def ui(self):
        return self.rc('ui')

    def expect(self, text):
        return wait(self.ui, lambda tree: text in tree, text)

    def press(self, name):
        self.expect(f'button "{name}"')
        assert 'handled:' in self.rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1'), name

    def toggle(self, name):
        assert 'handled:' in self.rc('ui', 'act', f'q=role=check_box name="{name}"', 'toggle', 'wait=1'), name

    def field(self, i, text):
        node = self.rc('ui', 'find', 'role=text_field', f'nth={i}')
        match = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
        assert match, node
        assert 'handled:' in self.rc('ui', 'type', f'node={match[1]}', f't={text}', 'from=0', f'to={len(match[2] or "")}')
        self.rc('key', 'c=ReturnKey', 'wait=1')

    def field_is(self, i, text):
        wait(lambda: self.rc('ui', 'find', 'role=text_field', f'nth={i}'),
             lambda node: f'text_field ="{text}"' in node, f'field {i} = {text}')

    def rect(self, query):
        answer = self.rc('ui', 'find', query)
        assert answer.startswith('#'), answer
        return tuple(map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', answer).groups()))

    def shift_row(self, name):
        x, y, width, height = self.rect(f'q=role=button name="{name}"')
        self.rc('mouse', 'k=click', f'x={x+width//2}', f'y={y+height//2}', 'shift=1', 'wait=1')

    def fit(self, view):
        self.press(view)
        self.rc('key', 'c=KeyF', 'wait=1')

    def pick_front(self, point, size, zoom=False):
        x, y, width, height = self.rect('role=canvas')
        spread = math.tan(math.radians(16))
        half = min(math.atan(spread * width / height), math.radians(16))
        scale = height * math.sin(half) / (1.08 * spread * math.hypot(*size))
        px, py = round(x + width/2 + scale*point[0]), round(y + height/2 - scale*point[1])
        if zoom:
            self.rc('mouse', 'k=scroll', f'x={px}', f'y={py}', 'dy=-420', 'dx=0', 'wait=1')
        for event in ('move', 'click'):
            self.rc('mouse', f'k={event}', f'x={px}', f'y={py}', 'wait=1')
        self.expect('Up to Face follows')

    def volume(self, name, expected):
        self.press(name)
        def settled(tree):
            match = re.search(r'\bvolume ([\d.]+) mm3', tree)
            return match and abs(float(match[1]) - expected) < .00051 and not any(
                note in tree for note in ('checking exact geometry', 'approximate:', 'about '))
        wait(self.ui, settled, f'{name}: exact volume {expected:.3f} mm3')
        print(f'ok   {name}: {expected:.3f} mm3', flush=True)

    def frame(self, name):
        self.rc('mouse', 'k=move', 'x=1300', 'y=780', 'wait=1')
        path = out / (name + '.png')
        self.rc('grab', f'out={path}')
        assert path.stat().st_size > 1000

    def save(self, path, end, version=22):
        self.press('Save')
        def saved(doc):
            return doc['version'] == version and any(i.get('combine', {}).get('end') == end for i in doc['items'])
        return wait(lambda: json.loads(path.read_text()), saved, f'{end} saved at version {version}')

@contextmanager
def opened(path, label):
    w = Window()
    with (out / (label + '.log')).open('w') as log:
        w.proc = subprocess.Popen([app, '--remote', path], env=env, stdout=log, stderr=log)
        try:
            wait(lambda: w.remote('ui'), lambda result: result.returncode == 0 and '3D view' in result.stdout, label)
            yield w
        except BaseException:
            if w.proc.poll() is None:
                (out / (label + '-failed.ui')).write_text(w.ui())
            raise
        finally:
            if w.proc.poll() is None:
                w.rc('quit')
                w.proc.wait(timeout=HANG_SECONDS)
            assert w.proc.returncode == 0

def item(i, name, position=(0, 0, 0), **kind):
    return dict(id=i, name=name, position=position, rotation=[0, 0, 0],
                color=[138, 160, 186], visible=True, **kind)

def box(i, name, size, position=(0, 0, 0)):
    return item(i, name, position, shape=dict(type='box', width=size[0], height=size[1], depth=size[2]))

def sketch(i, name, outlines, z=0):
    return item(i, name, (0, 0, z), sketch=dict(plane='xy', outlines=[dict(id=j, **shape) for j, shape in enumerate(outlines, 1)]))

def circle(i, name, center, radius, z=0):
    return item(i, name, (0, 0, z), sketch=dict(plane='xy',
                points=[dict(id=1, at=center)], curves=[dict(id=1, type='circle', center=1, radius=radius)],
                constraints=[], outlines=[dict(id=i, curves=[1])]))

def fixture(label, items, version=3):
    path = out / (label + '.solid')
    path.write_text(json.dumps(dict(format='solid-document', version=version, units='mm',
                                    next_id=len(items)+1, items=items)))
    return path

vents = fixture('vents', [
    box(1, 'Wall stock', (80, 40, 2), (0, 0, -1)),
    sketch(2, 'Five vents', [dict(type='rect', center=[x, 5], size=[8, 2]) for x in [-28, -14, 0, 14, 28]]),
])
with opened(vents, 'vents') as w:
    w.press('Five vents')
    w.shift_row('Wall stock')
    w.press('Extrude Cut')
    w.expect('Cut 1 is Blind at 10 mm. Change End or Depth on the right')
    w.field_is(1, 'Blind')
    w.field_is(2, '10')
    w.expect('check_box "Reverse Direction" off')
    w.field(1, 'Through All')
    w.volume('Cut 1', 6240)
    w.toggle('Reverse Direction')
    w.expect('6400 mm3')
    w.expect('check_box "Reverse Direction" on')
    w.expect('The cut removes no material')
    w.frame('00-reversed-through-all')
    w.press('Undo')
    w.volume('Cut 1', 6240)
    w.expect('check_box "Reverse Direction" off')
    for thickness in [2, 3, 10]:
        w.press('Wall stock')
        w.field(3, thickness)
        w.field(6, -thickness/2)
        w.volume('Cut 1', (3200 - 80) * thickness)
        w.field_is(1, 'Through All')
    w.fit('Front')
    w.frame('01-through-all')
    w.field(2, '2 mm')
    w.field_is(1, 'Blind')
    w.field_is(2, '2')
    w.volume('Cut 1', 32000 - 80*2)
    w.fit('Iso')
    w.frame('02-blind-grooves')
    w.press('Undo')
    w.volume('Cut 1', 31200)
    w.press('Redo')
    w.volume('Cut 1', 31840)
    w.press('Wall stock')
    w.field(3, 12)
    w.field(6, -6)
    w.volume('Cut 1', 3200*12 - 80*2)
    w.field_is(2, '2')
    w.field(1, 'Through All')
    w.volume('Cut 1', 3120*12)
    w.press('Wall stock')
    w.field(4, 200)
    w.volume('Cut 1', 3200*12)
    w.expect('The cut removes no material')
    w.press('Undo')
    w.volume('Cut 1', 3120*12)
    w.save(vents, 'through_all', 28)
with opened(vents, 'vents-reopened') as w:
    w.volume('Cut 1', 3120*12)
    w.field_is(1, 'Through All')
    w.expect('check_box "Reverse Direction" off')

def shell_inputs():
    return [
        box(1, 'Enclosure stock', (50, 40, 30)),
        item(2, 'Shell 1', (0, 0, 15), suppressed=False, shell=dict(
            source=1, thickness=2, open=dict(point=[0, 0, 15], normal=[0, 0, 1])),
            pick_names=[dict(faces=[dict(item=1, role='front')], description='the front of Enclosure stock')]),
    ]

cup = fixture('cup', shell_inputs() + [
    box(3, 'Rim trimmer', (52, 42, 10), (0, 0, 41)),
    item(4, 'Trim rim', suppressed=True, combine=dict(mode='cut', inputs=[2, 3])),
    circle(5, 'Boss profile', [0, 0], 4, z=2),
], 13)
boss_volume = lambda h: 2000*h - (46*36 - 16*math.pi)*(h-2)
with opened(cup, 'cup') as w:
    w.press('Boss profile')
    w.shift_row('Trim rim (suppressed)')
    w.press('Extrude')
    w.volume('Union 1', 13632 + 16*math.pi*10)
    w.press('Select')
    w.fit('Front')
    w.press('Union 1')
    w.field(1, 'Up to Face')
    w.expect('Click the flat face to extrude up to')
    w.pick_front((24, 0), (50, 40, 30), zoom=True)
    w.expect('Up to Face follows the front of Enclosure stock')
    w.volume('Union 1', boss_volume(30))
    w.press('Enclosure stock')
    w.field(3, 40)
    w.press('Shell 1')
    w.field(4, 20)
    w.volume('Union 1', boss_volume(40))
    w.fit('Iso')
    w.frame('03-boss-level-with-rim')
    w.press('Trim rim (suppressed)')
    w.toggle('Suppressed')
    w.press('Union 1 (failed)')
    w.expect('the front of Enclosure stock is gone')
    w.frame('04-missing-face')
    w.press('Undo')
    w.volume('Union 1', boss_volume(40))
    w.save(cup, 'up_to_face')
with opened(cup, 'cup-reopened') as w:
    w.volume('Union 1', boss_volume(40))
    w.field_is(1, 'Up to Face')

next_wall = fixture('first-wall', shell_inputs() + [
    circle(3, 'Bore profile', [5, 2], 3),
], 13)
next_volume = lambda t: 50*40*30 - (50-2*t)*(40-2*t)*(30-t) - 9*math.pi*t
with opened(next_wall, 'first-wall') as w:
    w.press('Bore profile')
    w.shift_row('Shell 1')
    w.press('Extrude Cut')
    w.expect('Cut 1 is Blind at 10 mm.')
    w.field(1, 'Up to Next')
    for thickness in [2, 5]:
        w.press('Shell 1')
        w.field(1, thickness)
        w.volume('Cut 1', next_volume(thickness))
        w.field_is(1, 'Up to Next')
    w.fit('Back')
    w.frame('05-up-to-next')
    w.save(next_wall, 'up_to_next')
with opened(next_wall, 'first-wall-reopened') as w:
    w.volume('Cut 1', next_volume(5))
    w.field_is(1, 'Up to Next')

print(f'v0.23 demo passed. Frames in {out}')
PY
demo_passed
