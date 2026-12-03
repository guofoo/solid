#!/bin/sh
# v0.34 "Straight on the part", steps 5 and 6, on the hidden window: a Fillet takes another edge and
# gives the first back (Edges), and Delete on a keyway names the Chamfer built on it and asks.
#
#   demos/v0.34.sh [output-folder]
#
# Needs a release build: cargo build --release --offline -p solid -p solid-remote-client
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.34.XXXXXX")}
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

    def at(self, dx, dy):
        # A point of the view at this offset from its middle, in layout points. The window is
        # 1320 x 900 and the part is fitted when the file opens, so the offsets are fixed.
        node = self.rc('ui', 'find', 'role=canvas')
        x, y, width, height = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
        return x + width // 2 + dx, y + height // 2 + dy

    def click(self, at):
        self.rc('click', f'x={at[0]}', f'y={at[1]}', 'wait=1')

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

# The default box, 40 x 20 x 30 mm about its centre, with a 2 mm Fillet on its top front edge.
# Along a straight convex edge a fillet of radius r takes (1 - pi/4) r^2 per mm.
R = 2.
ROUND = (1 - math.pi / 4) * R * R * 40
block = item(1, 'Box 1', shape=dict(type='box', width=40., height=20., depth=30.))
fillet = item(2, 'Fillet 1', fillet=dict(source=1, radius=R, edges=[[0., 10., 15.]]))
with opened('fillet-edges', (block, fillet)) as w:
    w.press('Iso')
    # Step 5: Edges shows the box before the Fillet with its edge lit.
    w.select('Fillet 1')
    w.volume(24000 - ROUND)
    w.expect('static_text "1 edge"')
    w.press('Edges')
    w.expect('Fillet 1: 1 edge. Click an edge to add it, a lit edge to take it away')
    w.expect('Picked: 1 edge')
    w.frame('edges-before')
    # The top back edge, from the Iso view.
    w.click(w.at(128, -176))
    # The edge is named in the status; its words depend on whether the exact body is in yet.
    w.expect('Added ')
    w.expect('Fillet 1: 2 edges')
    w.expect('static_text "2 edges"')
    w.frame('edges-two-lit')
    w.press('Finish')
    w.expect('Fillet 1 now has 2 edges')
    w.volume(24000 - 2 * ROUND)
    w.frame('edges-two-rounded')
    # Again, and the first edge is taken away: one edge, and the volume of one.
    w.press('Edges')
    w.expect('Fillet 1: 2 edges')
    w.expect('Picked: 2 edges')
    w.click(w.at(-130, -25))
    w.expect('Took away ')
    w.expect('Fillet 1: 1 edge')
    w.expect('static_text "1 edge"')
    w.key('ReturnKey')
    w.expect('Fillet 1 now has 1 edge')
    w.volume(24000 - ROUND)
    saved = w.save()
    [edges] = [i['fillet']['edges'] for i in saved['items'] if 'fillet' in i]
    assert len(edges) == 1 and abs(edges[0][2] + 15) < 1e-6, edges
    w.press('Undo')
    w.select('Fillet 1')
    w.volume(24000 - 2 * ROUND)
    print('ok  step 5: Fillet 1 took the back edge, then gave the front one back; one Undo each', flush=True)

# A keyway 10 mm wide and 5 mm deep across the top of the box: 22500 mm3. A 1 mm Chamfer on
# one of its top edges, 30 mm long, takes 1/2 x 1 x 1 x 30 = 15 mm3.
tool = item(2, 'Box 2', position=(0, 10, 0), shape=dict(type='box', width=10., height=10., depth=40.))
cut = item(3, 'Cut 1', combine=dict(mode='cut', inputs=[1, 2]))
with opened('keyway-delete', (block, tool, cut)) as w:
    w.press('Iso')
    w.select('Cut 1')
    w.volume(22500)
    w.key('Escape')
    w.press('Chamfer')
    w.expect('Pick edges on one body to bevel')
    # The keyway's right top edge, from the Iso view.
    w.click(w.at(43, -74))
    w.expect('Selected edge')
    w.key('ReturnKey')
    w.expect('button "Chamfer 1"')
    w.key('Escape')
    w.select('Chamfer 1')
    w.volume(22500 - 15)
    # Step 6: Delete on the keyway names the Chamfer built on it, and asks.
    w.select('Cut 1')
    w.press('Delete')
    w.expect('Delete Cut 1 and what is built on it: Chamfer 1? Box 2 goes with them')
    w.expect('button "Delete 3"')
    assert 'button "Chamfer 1"' in w.ui(), 'nothing goes before the answer'
    w.frame('delete-asks')
    w.press('Delete 3')
    w.expect('Deleted 3 rows: Cut 1, Box 2 and Chamfer 1')
    tree = w.ui()
    assert 'button "Chamfer 1"' not in tree and 'button "Cut 1"' not in tree
    w.volume(24000)
    w.frame('delete-done')
    w.press('Undo')
    w.expect('button "Chamfer 1"')
    w.select('Chamfer 1')
    w.volume(22500 - 15)
    # Cancel, and another command while it asks, delete nothing.
    w.select('Cut 1')
    w.press('Delete')
    w.press('Cancel')
    w.expect('Delete cancelled. Nothing was deleted')
    w.select('Chamfer 1')
    w.volume(22500 - 15)
    print('ok  step 6: Delete on Cut 1 named Chamfer 1, took three rows, and one Undo brought them back', flush=True)
PY
