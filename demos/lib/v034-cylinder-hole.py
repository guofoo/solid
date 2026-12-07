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

    def choice(self, button, name):
        self.press(button)
        self.expect(f'menu_item "{name}"')
        assert 'handled:' in self.rc('ui', 'act', f'q=role=menu_item name="{name}"', 'press', 'wait=1')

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

def selected(w, name, field=None):
    w.expect(f'button "{name}"')
    w.press(name)
    w.expect(f'text_field ="{field or name}"')

# Since v0.33.14 a part drilled across a cylinder is written to two decimals, one with four
# holes (the kernel's fitted edges where the cylinders cross): within half that step of the
# hand figure.
# Since v0.34.1 the hub, whose chamfered rim the keyway cuts (a fitted edge the bound counts),
# is written to one decimal: within half that step of the hand figure.
HUB = .06

def exact_volume(w, expected, tolerance=.006):
    def settled(tree):
        value = re.search(r'\bvolume ([0-9.]+) mm3', tree)
        return value and abs(float(value[1])-expected) < tolerance and 'checking exact geometry' not in tree
    wait(w.ui, settled, f'exact volume {expected:.6f} mm3')

def front(w, x, y, size, centre_y):
    cx, cy, width, height = w.canvas()
    spread = math.tan(math.radians(16))
    half = min(math.atan(spread*width/height), math.radians(16))
    scale = height*math.sin(half)/(1.08*spread*math.hypot(*size))
    w.click(round(cx+width/2+x*scale), round(cy+height/2-(y-centre_y)*scale))

# Half the Steinmetz solid, using complete elliptic integrals K and E.
def agm_elliptic(k):
    a, b, c, total, power = 1., math.sqrt(1-k*k), k, k*k/2, 1.
    for _ in range(40):
        a, b, c = (a+b)/2, math.sqrt(a*b), (a-b)/2
        power *= 2
        total += power*c*c/2
    big_k = math.pi/(2*a)
    return big_k, big_k*(1-total)

def half_steinmetz(R, r):
    K, E = agm_elliptic(r/R)
    return 4*R/3*((R*R+r*r)*E-(R*R-r*r)*K)

# The designer's hub before the Hole at a sketch point. The known stock
# volume is the fifth by-hand report's value for the original chamfers.
hub = out/'hub.solid'
data = json.loads((root/'docs/notes/2026-12-03/by-hand-6/hub-tapped-utn-fail.solid').read_text())
data['items'] = [i for i in data['items'] if i['id'] <= 9]
data['next_id'] = 10
hub.write_text(json.dumps(data))
stock = 93703.215
a, R, bore = 2.1, 22.5, 10
to_bore = half_steinmetz(R,a)-half_steinmetz(bore,a)
to_slot = half_steinmetz(R,a)-math.pi*a*a*12.8
# Growth adds one annular slice less the portion of the rectangular keyway
# outside the bore. The same chamfers follow the moving upper rim.
keyway = 6*12.8-3*math.sqrt(bore**2-3**2)-bore**2*math.asin(3/bore)
raised = stock + 10*(math.pi*(R**2-bore**2)-keyway)
with opened(hub, 'hub') as w:
    selected(w, 'Chamfer 1')
    exact_volume(w, stock, HUB)
    w.press('Front')
    w.press('Fit')
    front(w, 6, 25, (90,40,90), 20)
    w.expect('Selected: 1 face')
    w.press('Hole')
    w.expect('Created Hole 2')
    w.expect('From end')
    w.expect('from 0°, which is along local −Z')
    w.choice('Choose hole kind', 'Tapped')
    w.enter(6, 'M5')
    w.field(6, 'M5')
    w.choice('Choose depth', 'Up to Next')
    w.enter(3, '15')
    w.enter(4, '90')
    w.field(3, '15')
    w.field(4, '90')
    exact_volume(w, stock-to_bore, HUB)
    w.press('Iso')
    w.frame('hole-into-bore')
    print(f'ok  2 drilled into the bore, removed {to_bore:.6f} mm³', flush=True)

    selected(w, 'Sketch 1')
    w.press('Edit Sketch')
    w.press('Length 4 = 30 mm')
    w.enter(2, '40')
    w.expect('Length 4 = 40 mm')
    w.press('Finish Sketch')
    selected(w, 'Hole 2 (M5 tapped)', 'Hole 2')
    w.field(3, '15')
    exact_volume(w, raised-to_bore, HUB)
    print(f'ok  3 hub taller by 10 mm, same From end and drill volume', flush=True)

    w.enter(4, '0')
    w.field(4, '0')
    exact_volume(w, raised-to_slot, HUB)
    w.press('Section')
    w.expect('Section on')
    w.enter(0, 'Top')
    w.field(0,'Top')
    w.enter(1, '25')
    w.field(1,'25')
    w.press('Top')
    w.press('Fit')
    w.expect('From the side of Revolve 1 along Line 3')
    w.frame('hole-into-keyway')
    w.press('Section')
    w.press('Save')
    w.expect('Saved '+str(hub))
    print(f'ok  4 drilled into the keyway, removed {to_slot:.6f} mm³', flush=True)
    w.press('Circular Pattern')
    selected(w, 'Circular Pattern 1 (4 of 4 cut)', 'Circular Pattern 1')
    w.field(3, '4')
    exact_volume(w, raised-to_slot-3*to_bore, HUB)
    w.press('Section')
    w.expect('Section on')
    w.field(0, 'Top')
    w.field(1, '25')
    w.press('Fit')
    w.frame('four-holes')
    w.press('Section')
    w.press('Undo')
    selected(w, 'Hole 2 (M5 tapped)', 'Hole 2')
    exact_volume(w, raised-to_slot, HUB)
    print('ok  four copies use the hub axis and each enters its own wall', flush=True)
saved = json.loads(hub.read_text())
assert saved['version'] == 38, saved['version']
last = next(i['hole'] for i in saved['items'] if i['id'] == 10)
assert last['cylinder'] == {'from_end':15, 'angle':0, 'upper':False}, last
with opened(hub, 'hub-reopened') as w:
    selected(w, 'Hole 2 (M5 tapped)', 'Hole 2')
    exact_volume(w, raised-to_slot, HUB)

cylinder = out/'cylinder.solid'
cylinder.write_text(json.dumps(dict(format='solid-document', version=1, units='mm', next_id=2,
    items=[dict(id=1, name='Drill stock', shape=dict(type='cylinder', radius=20., height=30.),
              position=[0.,0.,0.], rotation=[0.,0.,0.], color=[138,160,186],visible=True)])))
with opened(cylinder, 'command-first') as w:
    selected(w, 'Drill stock')
    exact_volume(w, math.pi*400*30)
    w.press('Front')
    w.press('Fit')
    x,y,width,height = w.canvas()
    w.click(x+8,y+8)
    w.press('Hole')
    w.expect('Click a flat or cylindrical face')
    w.click(x+width//2+25,y+height//2)
    w.expect('Created Hole 1')
    exact_volume(w, math.pi*400*30-2*half_steinmetz(20.,2.5))
    w.expect('button "Other end"')
    w.press('Other end')
    w.expect('Measuring From end from the other end')
    exact_volume(w, math.pi*400*30-2*half_steinmetz(20.,2.5))
    print('ok  command-first cylinder Hole and Other end', flush=True)

ball = out/'ball.solid'
ball.write_text(json.dumps(dict(format='solid-document', version=1, units='mm', next_id=2, items=[
    dict(id=1, name='Ball', shape=dict(type='sphere',radius=15.), position=[0.,0.,0.], rotation=[0.,0.,0.],
         color=[138,160,186],visible=True)
])))
with opened(ball, 'ball') as w:
    selected(w, 'Ball')
    exact_volume(w, 4*math.pi*15**3/3)
    x,y,width,height = w.canvas()
    w.click(x+8,y+8)
    w.press('Hole')
    w.expect('Click a flat or cylindrical face')
    w.click(x+width//2+10,y+height//2)
    w.expect('press Plane for a plane over the face, Sketch on Face with the plane selected, Point where the hole goes, Finish Sketch, then Hole')
    assert 'Created Hole' not in w.ui()
    print('ok  7 a ball asks for Plane, Sketch on Face, Point and Hole', flush=True)
