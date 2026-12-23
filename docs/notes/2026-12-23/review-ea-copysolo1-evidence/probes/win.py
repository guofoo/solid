"""Review EA, item 7: a hidden window of one tree, driven through the remote client.
Usage: python3 -I win.py <tree-root> <doc-copy> <label> <outdir> <script-name>
Each script is a function below. The window is ended with the remote client's quit, never a signal.
"""
import os, re, subprocess, sys, time, json
from pathlib import Path

HANG = 120
root, doc, label, out, which = sys.argv[1:6]
root, doc, out = Path(root), Path(doc), Path(out)
out.mkdir(parents=True, exist_ok=True)
app = root / 'target/release/solid'
remote = root / 'target/release/solid-remote'
base = Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ea')
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1',
           SOLID_DATA_DIR=str(base / 'data' / label), SOLID_LOCK_DIR=str(base / 'locks' / label))
(base / 'data' / label).mkdir(parents=True, exist_ok=True)
(base / 'locks' / label).mkdir(parents=True, exist_ok=True)
log = open(out / f'{label}.txt', 'w')

def note(*a):
    print(*a, file=log, flush=True)
    print(*a, flush=True)

def wait(read, accept, what):
    deadline = time.monotonic() + HANG
    v = None
    while time.monotonic() < deadline:
        v = read()
        if accept(v):
            return v
        time.sleep(.1)
    raise AssertionError(f'waited for {what}: {str(v)[-2000:]}')

class W:
    def rc(self, *a):
        r = subprocess.run([str(remote), str(self.p.pid), *a], text=True, capture_output=True, timeout=HANG)
        r.check_returncode()
        return r.stdout
    def ui(self):
        return self.rc('ui')
    def expect(self, text):
        return wait(self.ui, lambda t: text in t, text)
    def press(self, name):
        r = self.rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
        assert 'handled:' in r, (name, r)
    def fields(self):
        t = self.rc('ui', 'find', 'role=text_field', 'json=1')
        return t
    def field_nodes(self):
        tree = self.ui()
        return re.findall(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', tree)
    def enter_node(self, node, old, text):
        r = self.rc('ui', 'type', f'node={node}', f't={text}', 'from=0', f'to={len(old)}')
        assert 'handled:' in r, r
        self.rc('key', 'c=ReturnKey', 'wait=1')
    def settled(self):
        return wait(self.ui, lambda t: 'mm, volume ' in t and 'checking exact geometry' not in t, 'settled')
    def grab(self, name):
        self.rc('grab', f'out={out / (label + "-" + name + ".png")}')

def dump(w, name):
    t = w.ui()
    (out / f'{label}-{name}.tree.txt').write_text(t)
    return t

def explore(w):
    wait(w.ui, lambda t: 'button "Hole 1"' in t, 'Hole 1 row')
    t = dump(w, 'opened')
    names = re.findall(r'button "([^"]+)"', t)
    note('buttons:', names)
    for n in names:
        if n == 'Hole 1':
            w.press(n)
            time.sleep(0)  # no wait by time: the tree is read until the fields come
            wait(w.ui, lambda t: 'text_field' in t, 'fields')
            dump(w, 'hole-selected')
            break


def fields_text(w):
    t = w.ui()
    rows = re.findall(r'(static_text "[^"]*"|text_field(?: ="[^"]*")?|button "[^"]*")', t)
    return t, rows

def show(w, tag):
    t = dump(w, tag)
    i = t.find('"Properties"')
    seg = t[i:]
    items = re.findall(r'(?:static_text|text_field|button|check_box)(?: ="[^"]*"| "[^"]*")?', seg)
    note(tag, '::', ' | '.join(items)[:3000])
    st = re.findall(r'static_text "([^"]*(?:mm|Hole|gone|split|built|Measuring|checking)[^"]*)"', t)
    note(tag, 'status ::', ' || '.join(st)[:1500])
    return t

def select(w, name):
    wait(w.ui, lambda t: f'button "{name}"' in t, name)
    w.press(name)
    wait(w.ui, lambda t: f'text_field ="{name}"' in t, f'{name} selected')

def settle_fields(w, name):
    # The fields are read until the hole's position fields are no longer waiting (no "…" placeholders),
    # then until the tree reads the same ten times running (an observable condition, no clock).
    wait(w.ui, lambda t: f'text_field ="{name}"' in t and 'Measuring' not in t and 'checking exact geometry' not in t, f'{name} fields settled')
    seen = {'last': None, 'same': 0}
    def steady(t):
        t = re.sub(r'#[a-f0-9]+ ', '', t)
        seen['same'] = seen['same'] + 1 if t == seen['last'] else 0
        seen['last'] = t
        return seen['same'] >= 10
    return wait(w.ui, steady, f'{name} panel steady')

def node_of(w, value, nth=0):
    t = w.ui()
    hits = [m for m in re.finditer(r'#([a-f0-9]+) text_field ="([^"]*)"', t) if m[2] == value]
    return hits[nth][1] if len(hits) > nth else None

def w1(w):
    """Bosses 15 apart, centred Hole on copy 2 (made by the base); close the spacing to 10."""
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, '1-hole-apart'); w.grab('1-hole-apart')
    select(w, 'Linear Pattern 1'); show(w, '2-pattern')
    n = node_of(w, '15') or node_of(w, '15.000') or node_of(w, '15 mm')
    note('spacing node', n)
    old = re.search(rf'#{n} text_field ="([^"]*)"', w.ui())[1]
    w.enter_node(n, old, '10')
    wait(w.ui, lambda t: re.search(rf'#{n} text_field ="10', t), 'spacing 10')
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, '3-hole-joined'); w.grab('3-hole-joined')
    w.press('Undo'); select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, '4-hole-undone')
    w.press('Redo'); select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, '5-hole-redone'); w.grab('5-hole-redone')
    w.press('Save'); wait(w.ui, lambda t: 'Saved' in t, 'Saved'); show(w, '6-saved')

def w1b(w):
    """The file w1 saved, opened again."""
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, '7-reopened'); w.grab('7-reopened')

def w_radial(w):
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, 'r1-apart'); w.grab('r1-apart')
    select(w, 'Linear Pattern 1'); show(w, 'r2-pattern')
    n = node_of(w, '15')
    old = re.search(rf'#{n} text_field ="([^"]*)"', w.ui())[1]
    w.enter_node(n, old, '10')
    wait(w.ui, lambda t: re.search(rf'#{n} text_field ="10', t), 'spacing 10')
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, 'r3-joined'); w.grab('r3-joined')
    w.press('Undo'); select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, 'r4-undone')
    w.press('Redo'); select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, 'r5-redone'); w.grab('r5-redone')

import math
def canvas(w):
    node = w.rc('ui', 'find', 'role=canvas')
    return tuple(map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups()))

def screen(w, bounds, point, view):
    x, y, width, height = canvas(w)
    lo, hi = bounds
    center = [(a+b)/2 for a, b in zip(lo, hi)]
    scale = math.tan(math.radians(16))
    half = min(math.atan(scale*width/height), math.radians(16))
    distance = .54*math.dist(lo, hi)/math.sin(half)
    yaw, pitch = dict(Front=(0,0), Top=(0,math.pi/2))[view]
    right = (math.cos(yaw),0,-math.sin(yaw))
    up = (-math.sin(pitch)*math.sin(yaw),math.cos(pitch),-math.sin(pitch)*math.cos(yaw))
    # the view's y is up: map the model's (x, y, z) to the view's (x, z, -y)
    p = (point[0], point[2], -point[1]); c = (center[0], center[2], -center[1])
    relative = [a-b for a,b in zip(p,c)]
    k = height/(2*scale*distance)
    project = lambda v: sum(a*b for a,b in zip(v,relative))
    return round(x+width/2+k*project(right)), round(y+height/2-k*project(up))

def click(w, x, y):
    for kind in ('move', 'click'):
        w.rc('mouse', f'k={kind}', f'x={x}', f'y={y}', 'wait=1')

def w2(w):
    """Bosses already 10 apart: click copy 2's top at (12, 2), press Hole, then Centre."""
    wait(w.ui, lambda t: 'button "Linear Pattern 1"' in t, 'tree')
    w.press('Top'); w.press('Fit')
    bounds = ((-5, -5, 0), (15, 5, 10))
    sx, sy = screen(w, bounds, (12, 2, 10), 'Top')
    note('click at', sx, sy)
    w.press('Select'); click(w, sx, sy)
    show(w, 'c1-clicked')
    w.press('Hole')
    wait(w.ui, lambda t: 'button "Hole 1"' in t, 'Hole 1 made')
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1')
    wait(w.ui, lambda t: re.search(r'static_text "X" \| text_field', ' | '.join(re.findall(r'(?:static_text|text_field)(?: ="[^"]*"| "[^"]*")?', t))) is not None, 'X field')
    show(w, 'c2-made'); w.grab('c2-made')
    w.press('Centre')
    wait(w.ui, lambda t: 'centred' in t.lower() or 'Centred' in t, 'centred')
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1')
    show(w, 'c3-centred'); w.grab('c3-centred')

def w_edges(w):
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, 'e1-apart'); w.grab('e1-apart')
    select(w, 'Linear Pattern 1')
    n = node_of(w, '15')
    old = re.search(rf'#{n} text_field ="([^"]*)"', w.ui())[1]
    w.enter_node(n, old, '10')
    wait(w.ui, lambda t: re.search(rf'#{n} text_field ="10', t), 'spacing 10')
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, 'e2-joined'); w.grab('e2-joined')
    w.press('Centre')
    wait(w.ui, lambda t: 'Centred on face' in t, 'centred')
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, 'e3-centred'); w.grab('e3-centred')

def w_turned(w):
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, 't1-made'); w.grab('t1-made')
    w.press('Centre')
    wait(w.ui, lambda t: 'Centred on face' in t, 'centred')
    select(w, 'Hole 1'); settle_fields(w, 'Hole 1'); show(w, 't2-centred'); w.grab('t2-centred')

SCRIPTS = {'turned': w_turned, 'edges': w_edges, 'w2': w2, 'explore': explore, 'w1': w1, 'w1b': w1b, 'radial': w_radial}

w = W()
with open(out / f'{label}.app.log', 'w') as sink:
    w.p = subprocess.Popen([str(app), '--remote', str(doc)], env=env, stdout=sink, stderr=sink)
    try:
        wait(lambda: subprocess.run([str(remote), str(w.p.pid), 'ui'], text=True, capture_output=True, timeout=HANG),
             lambda r: r.returncode == 0 and '3D view' in r.stdout, 'window ready')
        note('started', label, 'pid', w.p.pid, time.strftime('%c'))
        SCRIPTS[which](w)
    finally:
        if w.p.poll() is None:
            w.rc('quit')
            w.p.wait(timeout=HANG)
        note('ended by quit; exit', w.p.poll(), time.strftime('%c'))
