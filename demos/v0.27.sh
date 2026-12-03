#!/bin/sh
# v0.27 Exchange in. Hidden windows, no system file pickers.
# SOLID_STEP_SAMPLES may point at the owner's five exported STEP files.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-v027.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
cd "$root"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
cargo build --release --offline -p solid-model --example save_import
python3 -B - "$root" "$out" <<'PY'
import contextlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root, parent = (Path(p).resolve() for p in sys.argv[1:])
out = Path(tempfile.mkdtemp(dir=parent, prefix="exchange-in-"))
app = root / 'target/release/solid'
remote = app.with_name('solid-remote')
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1', SOLID_ENGINE_TRACE='1')
reader = root / 'crates/engine/tests/step_readback/check.py'
fixtures = root / 'crates/engine/tests/step_fixtures'
print(f'Frames and files in {out}', flush=True)

def export(src, target, ok=True):
    mode = '--export-stl' if target.suffix == '.stl' else '--export-step'
    p = subprocess.run([app, mode, target, src], env=env, capture_output=True, text=True, timeout=HANG_SECONDS)
    log = p.stdout + p.stderr
    target.with_suffix(target.suffix + '.log').write_text(log)
    assert (p.returncode == 0) == ok, log
    if ok:
        assert target.is_file() and 'Exported ' in log, log
    return log

def stats(path):
    return json.loads(subprocess.check_output([sys.executable, '-B', reader, path], text=True, timeout=HANG_SECONDS))

def close(actual, expected):
    assert math.isclose(actual, expected, rel_tol=1e-6, abs_tol=.00051), (actual, expected)

def data(path):
    return path.read_bytes().split(b'\nDATA;')[1]

samples = [
    ('bracket', [116586.568], 27622.663, [19]),
    ('flange', [77851.393], 21652.790, [20]),
    ('plate', [37021.947, 1979.203], 13698.761, [13,5]),
    ('handle-and-funnel', [5247.895], 1679.071, [3]),
    ('exchange-coupon', [89970.100], 20260.546, [30]),
]
for stem, volumes, area, faces in samples:
    src = out / (stem + '.step')
    if os.environ.get('SOLID_STEP_SAMPLES'):
        shutil.copyfile(Path(os.environ['SOLID_STEP_SAMPLES']) / src.name, src)
    else:
        folder = 'app/tests/data' if stem == 'exchange-coupon' else 'samples'
        export(root / folder / (stem + '.solid'), src)
    second = out / (stem + '-second.step')
    third = out / (stem + '-third.step')
    export(src, second)
    bodies = stats(second)
    assert len(bodies) == len(volumes)
    for body, v, n in zip(bodies, volumes, faces):
        close(body['volume'], v)
        assert body['faces'] == n, body
    close(sum(b['area'] for b in bodies), area)
    export(second, third)
    assert data(second) == data(third), stem
    print(f'ok   {stem}: {len(bodies)} solid(s), volumes {volumes}, stable STEP', flush=True)

inch = fixtures / 'inch-tetrahedron.stp'
metric = out / 'metric.step'
export(inch, metric)
gauge, = stats(metric)
close(gauge['volume'], 25.4**3/6)
close(gauge['area'], 25.4**2*(3+math.sqrt(3))/2)
assert gauge['name'] == "Gauge 'A' Ø😀", gauge
mixed = out / 'mixed.step'
mixed.write_text(inch.read_text().replace('(#91),#303', '(#91,#403),#303').replace('ENDSEC;\nEND-ISO',
    "#400=OFFSET_SURFACE('',#58,.5,.F.);\n#401=ADVANCED_FACE('',(#54),#400,.T.);\n"
    "#402=CLOSED_SHELL('',(#401,#69,#79,#89));\n#403=MANIFOLD_SOLID_BREP('Housing',#402);\nENDSEC;\nEND-ISO"))
good = out / 'good.step'
log = export(mixed, good)
assert "Solid 2 'Housing' was left out" in log and 'face #401' in log and 'OFFSET_SURFACE' in log, log
assert stats(good) == [gauge]
broken = out / 'broken.step'
broken.write_text(inch.read_text().replace('ENDSEC;\nEND-ISO', 'ENDSEC\nEND-ISO'))
target = out / 'refused.step'
assert 'STEP line' in export(broken, target, False) and not target.exists()
target.write_bytes(b'previous output')
assert 'STEP line' in export(broken, target, False) and target.read_bytes() == b'previous output'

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



bounds = ((-60,0,-40),(60,35,40))
bracket = out / 'bracket.step'
with opened(bracket, 'import') as w:
    w.expect('Imported 1 body from bracket.step')
    w.press('bracket')
    close(w.volume(), 116586.568)
    w.press('Fit')
    w.press('Iso')
    w.press('Measure')
    w.click(*screen(w, bounds, (-8/math.sqrt(2),29,-8/math.sqrt(2)), 'Iso'))
    w.expect('Axis of bracket: diameter 16 mm')
    w.frame('imported-bore')

# Stage the native path using the model's normal importer and serializer.
# The button's accepted filename is tested separately in demos/manual/dialogs.sh.
native = out / 'edited.solid'
subprocess.run([app.parent/'examples/save_import', bracket, native], check=True, timeout=HANG_SECONDS)
bracket.unlink()
with opened(native, 'edit') as w:
    w.expect('Opened edited.solid')
    w.press('bracket')
    close(w.volume(), 116586.568)
    w.press('Top')
    w.press('Fit')
    w.click(*screen(w, bounds, (32,10,0), 'Top'))
    w.press('Hole')
    w.expect('Created Hole 1')
    w.press('Hole 1')
    close(w.volume(), 116390.218)
    w.click(*screen(w, bounds, (0,10,40), 'Top'))
    w.press('Fillet')
    w.expect('Created Fillet 1')
    w.press('Fillet 1')
    close(w.volume(), 116064.002)
    w.press('Iso')
    w.press('Section')
    w.expect('Section on')
    w.frame('edited-section')
    w.press('Save')
    w.expect('Saved ')
saved = json.loads(native.read_text())
base, drilled, rounded = saved['items']
assert 'ISO-10303-21;' in base['imported_step'] and base['name'] == 'bracket'
pick, = drilled['pick_names']
assert pick['faces'] == [dict(item=base['id'], role='imported face 10')] and pick['anchor'] == [32,10,0]
assert len(rounded['pick_names'][0]['faces']) == 2

with opened(native, 'reopen') as w:
    w.expect('Opened edited.solid')
    w.press('Fillet 1')
    close(w.volume(), 116064.002)
    w.press('Fit')
    w.press('Iso')
    w.frame('reopened')
edited = out / 'edited.step'
again = out / 'edited-again.step'
export(native, edited)
export(edited, again)
body, = stats(again)
close(body['volume'], 116064.002)
stl = out / 'edited.stl'
export(again, stl)
mesh = stl.read_bytes()
count, = struct.unpack_from('<I', mesh, 80)
assert count > 0 and len(mesh) == 84 + count*50
print('ok   hole and fillet on named imported geometry, section, save and reopen without the source, STEP and STL.')
print('ok   v0.27: inch conversion, partial success, error location, previous output preserved.')
PY
demo_passed
