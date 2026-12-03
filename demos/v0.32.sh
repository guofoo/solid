#!/bin/sh
# v0.32 "Holes where a designer puts them" on the hidden window: an oil hole drilled from a
# point on a plane over a round boss, Up to Next into its bore, that follows the boss and the
# bore; a countersunk hole placed From two edges of the part under a joined rim, that follows
# the plate; and the way a round face is told.
#
#   demos/v0.32.sh [output-folder]
#
# Needs a release build:  cargo build --release --offline -p solid -p solid-remote-client
#
# The oil hole's volume: a drill of radius r square to a tube's axis, through its wall into
# its bore, removes S(R, r) - S(RB, r), where S(R, r) = (4R/3)[(R^2 + r^2)E(k) - (R^2 - r^2)K(k)],
# k = r/R, is half the Steinmetz solid of two crossing cylinders (K, E: complete elliptic
# integrals, by the arithmetic-geometric mean).
set -eu
unset SOLID_DATA_DIR
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.32.XXXXXX")}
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

def item(i, name, position=(0, 0, 0), rotation=(0, 0, 0), **geometry):
    return dict(id=i, name=name, position=position, rotation=rotation,
                color=(138, 160, 186), visible=True, **geometry)

def fixture(path, items, version):
    path.write_text(json.dumps(dict(format='solid-document', version=version, units='mm',
                                    next_id=len(items)+1, items=items)))

# Since v0.33.14 a part drilled across a cylinder is written to two decimals (the kernel's
# fitted edge where the cylinders cross): within half that step of the hand figure.
DRILLED = .006

def equal_volume(w, value, tolerance=.002):
    measured = wait(w.volume, lambda v: abs(v-value) < tolerance, f'exact volume {value}')
    assert abs(measured-value) < tolerance, (measured, value)
    return measured

def selected(w, name):
    w.expect(f'button "{name}"')
    w.press(name)
    w.expect(f'text_field ="{name}"')

def screen(w, bounds, point, view, depth_offset=0):
    x, y, width, height = w.canvas()
    lo, hi = bounds
    center = [(a+b)/2 for a, b in zip(lo, hi)]
    scale = math.tan(math.radians(16))
    half = min(math.atan(scale*width/height), math.radians(16))
    distance = .54*math.dist(lo, hi)/math.sin(half)
    yaw, pitch = dict(Front=(0,0), Top=(0,math.pi/2))[view]
    right = (math.cos(yaw),0,-math.sin(yaw))
    up = (-math.sin(pitch)*math.sin(yaw),math.cos(pitch),-math.sin(pitch)*math.cos(yaw))
    relative = [a-b for a,b in zip(point,center)]
    k = height/(2*scale*(distance-depth_offset))
    project = lambda v: sum(a*b for a,b in zip(v,relative))
    return round(x+width/2+k*project(right)), round(y+height/2-k*project(up))

def agm_elliptic(k):
    a, b, c, total, power = 1., math.sqrt(1-k*k), k, k*k/2, 1.
    for _ in range(40):
        a, b, c = (a+b)/2, math.sqrt(a*b), (a-b)/2
        power *= 2
        total += power*c*c/2
    big_k = math.pi/(2*a)
    return big_k, big_k*(1-total)

def steinmetz_half(R, r):
    K, E = agm_elliptic(r/R)
    return 4*R/3*((R*R+r*r)*E-(R*R-r*r)*K)

def tube(R, RB, L=40):
    return math.pi*(R*R-RB*RB)*L

# 1. The boss: a tube R 20, bore 10, 40 long along Z, its axis on the origin; Plane 1 is 30
# above it, and Sketch 1 on the plane has one Point over the boss's middle.
boss = out/'oil-boss.solid'
sideways = (90, 0, 0)
fixture(boss, [
    item(1, 'Boss outside', rotation=sideways, shape=dict(type='cylinder', radius=20., height=40.)),
    item(2, 'Bore', rotation=sideways, shape=dict(type='cylinder', radius=10., height=60.)),
    item(3, 'Boss', combine=dict(mode='cut', inputs=[1, 2])),
    item(4, 'Plane 1', plane=dict(offset=30., base='xz')),
    item(5, 'Sketch 1', plane_link=dict(plane=4, separate=False),
         sketch=dict(plane='xy', next_ids=[2, 1, 1], points=[dict(id=1, at=[0., 0.])], curves=[], constraints=[], outlines=[])),
], 19)
r = 3.
with opened(boss, 'oil-boss') as w:
    selected(w, 'Boss')
    equal_volume(w, tube(20, 10))
    selected(w, 'Sketch 1')
    w.press('Hole')
    w.expect('Created Hole 1: at the point of sketch 1')
    selected(w, 'Hole 1')
    w.enter(1, '6')
    w.field(1, '6')
    # Depth is a list: Blind, Through All, Up to Next.
    w.enter(2, 'Up to Next')
    w.field(2, 'Up to Next')
    oil = steinmetz_half(20, r)-steinmetz_half(10, r)
    equal_volume(w, tube(20, 10)-oil, DRILLED)
    w.press('Front')
    w.frame('oil-hole')
    print('ok  1 oil hole 6 mm from Plane 1 Up to Next into the bore: %.3f mm3 (removed %.3f)' % (tube(20, 10)-oil, oil), flush=True)
    # 2. The boss rises through its plane (R 20 to 33, the plane is at 30), then the bore
    # grows (10 to 14): the hole still starts on the boss and ends in the bore.
    for name, value, (R, RB) in [('Boss outside', '33', (33, 10)), ('Bore', '14', (33, 14))]:
        selected(w, name)
        w.enter(1, value)
        w.field(1, value)
        selected(w, 'Hole 1')
        oil = steinmetz_half(R, r)-steinmetz_half(RB, r)
        equal_volume(w, tube(R, RB)-oil, DRILLED)
        print('ok  2 boss R %d, bore R %d: the oil hole still ends in the bore: %.3f mm3' % (R, RB, tube(R, RB)-oil), flush=True)
    w.frame('oil-hole-raised')
    w.press('Save')
    w.expect('Saved '+str(boss))
saved = json.loads(boss.read_text())
# Version 33 since v0.32.1: a Hole at sketch points keeps the side its plane is on (N-088).
assert saved['version'] == 33, saved['version']
assert any(i.get('hole', {}).get('end') == 'next' for i in saved['items']), saved
with opened(boss, 'oil-boss-reopened') as w:
    selected(w, 'Hole 1')
    w.field(2, 'Up to Next')
    equal_volume(w, tube(33, 14)-(steinmetz_half(33, r)-steinmetz_half(14, r)), DRILLED)
print('ok  saved at version 33 and reopened to the same part', flush=True)

# A noncylindrical round face still tells the Plane / Point workflow.
ball = out/'ball.solid'
fixture(ball, [item(1, 'Ball',shape=dict(type='sphere', radius=15.))], 1)
with opened(ball, 'round-face-help') as w:
    selected(w, 'Ball')
    equal_volume(w, 4*math.pi*15**3/3)
    x, y, width, height = w.canvas()
    w.click(x+width//2+10, y+height//2)
    w.expect('Picked: 1 face')
    w.press('Hole')
    w.expect('A hole on this round face is drilled from a point on a plane over it: press Plane for a plane over the face, Sketch on Face with the plane selected, Point where the hole goes, Finish Sketch, then Hole')
    print('ok  4 a ball face and Hole: the status tells the way', flush=True)

# 3. The cover: a plate 100 x 4 x 60 and a rim 2 wide and 3 high joined round its top.
cover = out/'cover.solid'
def cover_items(w, d):
    return [
        item(1, 'Plate', (0, 2, 0), shape=dict(type='box', width=w, height=4., depth=d)),
        item(2, 'Rim outside', (0, 5.5, 0), shape=dict(type='box', width=w, height=3., depth=d)),
        item(3, 'Rim inside', (0, 5.5, 0), shape=dict(type='box', width=w-4, height=5., depth=d-4)),
        item(4, 'Rim', combine=dict(mode='cut', inputs=[2, 3])),
        item(5, 'Cover', combine=dict(mode='union', inputs=[1, 4])),
    ]
fixture(cover, cover_items(100., 60.), 10)
solid = lambda w, d: w*4*d + (w*d-(w-4)*(d-4))*3
bounds = ((-50, 0, -30), (50, 7, 30))
with opened(cover, 'cover') as w:
    selected(w, 'Cover')
    equal_volume(w, solid(100, 60))
    w.press('Top')
    w.press('Fit')
    w.click(*screen(w, bounds, (-14, 4, 8), 'Top', .5))
    w.expect('Picked: 1 face')
    w.press('Hole')
    w.expect('Created Hole 1')
    selected(w, 'Hole 1')
    w.enter(5, 'Countersink')
    w.field(5, 'Countersink')
    w.enter(6, 'M4')
    w.field(6, 'M4')
    w.press('From two edges')
    w.expect('Pick the first straight edge')
    # The view shows the part with the hole in it while the edges are picked (F11).
    w.frame('cover-picking-edges')
    w.press('Top')
    w.press('Fit')
    # Two outer edges of the part, on the rim's top: not edges of the hole's face.
    w.click(*screen(w, bounds, (-50, 7, 6), 'Top', 3.5))
    w.expect('Pick the second straight edge')
    w.click(*screen(w, bounds, (12, 7, -30), 'Top', 3.5))
    w.expect('Hole placed by its distances from two edges')
    w.expect('Edge 1')
    w.enter(3, '8')
    w.field(3, '8')
    w.enter(4, '8')
    w.field(4, '8')
    placed = w.volume()
    countersink = solid(100, 60)-placed
    assert 0 < countersink < 200, countersink
    w.press('Iso')
    w.frame('cover-countersink')
    print('ok  3 countersunk M4 From two outer edges of the part, 8 and 8 (removes %.3f mm3)' % countersink, flush=True)
    # The plate grows to 160 long: the hole is still 8 from both edges.
    for name, value in [('Plate', '160'), ('Rim outside', '160'), ('Rim inside', '156')]:
        selected(w, name)
        w.enter(1, value)
        w.field(1, value)
    w.press('Hole 1 (M4 countersink)')
    w.expect('text_field ="Hole 1"')
    w.field(3, '8')
    w.field(4, '8')
    equal_volume(w, solid(160, 60)-countersink)
    w.press('Top')
    w.press('Fit')
    longer = ((-80, 0, -30), (80, 7, 30))
    # Where the hole was, 8 from the old end, is plate top now.
    w.click(*screen(w, longer, (-42, 4, -22), 'Top', .5))
    w.expect('Picked: 1 face')
    w.frame('cover-longer')
    w.press('Save')
    w.expect('Saved '+str(cover))
    print('ok  3 the plate 160 long: the hole is 8 from both edges: %.3f mm3' % (solid(160, 60)-countersink), flush=True)
print('PASS v0.32')
PY
demo_passed
