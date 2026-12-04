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

def exact_volume(w, expected):
    def settled(tree):
        value = re.search(r'\bvolume ([0-9.]+) mm3', tree)
        return value and abs(float(value[1])-expected) < .001 and 'checking exact geometry' not in tree
    wait(w.ui, settled, f'exact volume {expected:.6f} mm3')

def front(w, x, y, size, centre_y):
    cx, cy, width, height = w.canvas()
    spread = math.tan(math.radians(16))
    half = min(math.atan(spread*width/height), math.radians(16))
    scale = height*math.sin(half)/(1.08*spread*math.hypot(*size))
    w.click(round(cx+width/2+x*scale), round(cy+height/2-(y-centre_y)*scale))


# Step 8 (decision N-093): the designer's shaft of the seventh by-hand session before its
# groove, with the groove's section drawn beside the axis (demos/fixtures/v034-shaft.solid).
# A groove of width w between radii r and R removes pi (R^2 - r^2) w.
def groove(R, r, w, angle=360.):
    return math.pi*(R*R-r*r)*w*angle/360.

shaft = out/'shaft.solid'
shaft.write_text((root/'demos/fixtures/v034-shaft.solid').read_text())
before = 60879.877
with opened(shaft, 'shaft') as w:
    selected(w, 'Chamfer 1')
    exact_volume(w, before)
    selected(w, 'Sketch 2')
    w.press('Edit Sketch')
    w.expect('Finish Sketch')
    w.press('Revolve Cut')
    w.expect('Revolve Cut needs an axis: Sketch 2 has no centreline')
    w.expect('menu_item "Horizontal axis"')
    assert 'handled:' in w.rc('ui', 'act', 'q=role=menu_item name="Horizontal axis"', 'press', 'wait=1')
    w.expect('Cut 1 cuts 360 degrees about Horizontal axis')
    w.expect('button "Revolve 2"')
    exact_volume(w, before-groove(10, 9, 1.5))
    assert '60790.341' in w.ui()
    w.press('Section')
    w.expect('Section on')
    w.field(0, 'Front')
    w.press('Front')
    w.press('Fit')
    w.frame('groove-section')
    w.press('Section')
    print(f'ok  8 Revolve Cut pressed in the sketch: groove 1.5 wide, 18 at its bottom, removed {groove(10, 9, 1.5):.6f} mm³', flush=True)

    w.enter(1, '90')
    w.expect('Angle 90 degrees')
    exact_volume(w, before-groove(10, 9, 1.5, 90))
    w.press('Undo')
    w.field(1, '360')
    exact_volume(w, before-groove(10, 9, 1.5))
    print(f'ok  8 Angle 90 on the Cut removes a quarter, {groove(10, 9, 1.5, 90):.6f} mm³; Undo', flush=True)

    selected(w, 'Sketch 2')
    w.press('Edit Sketch')
    w.press('Distance Point 1 to Horizontal axis = 9 mm')
    w.enter(2, '8.5')
    w.expect('Distance Point 1 to Horizontal axis = 8.5 mm')
    w.press('Finish Sketch')
    selected(w, 'Cut 1')
    exact_volume(w, before-groove(10, 8.5, 1.5))
    w.press('Save')
    w.expect('Saved '+str(shaft))
    print(f'ok  8 bottom changed to 17: the groove is deeper, removed {groove(10, 8.5, 1.5):.6f} mm³', flush=True)
saved = json.loads(shaft.read_text())
cut = next(i for i in saved['items'] if i['name'] == 'Cut 1')
tool = next(i for i in saved['items'] if i['id'] == cut['combine']['inputs'][1])
assert cut['combine']['mode'] == 'cut' and tool['revolve']['angle'] == 360, (cut, tool)
with opened(shaft, 'shaft-reopened') as w:
    selected(w, 'Cut 1')
    exact_volume(w, before-groove(10, 8.5, 1.5))
    w.field(1, '360')
    w.field(2, 'Horizontal axis')

# Command first (N-087): Revolve Cut pressed with nothing selected asks for the sketch.
first = out/'shaft-command-first.solid'
first.write_text((root/'demos/fixtures/v034-shaft.solid').read_text())
with opened(first, 'command-first-groove') as w:
    selected(w, 'Chamfer 1')
    exact_volume(w, before)
    x, y, width, height = w.canvas()
    w.click(x+8, y+8)
    w.expect('static_text "Nothing selected"')
    w.press('Revolve Cut')
    w.expect('Pick an unused closed sketch in the tree to cut a revolve from the part.')
    w.press('Sketch 2')
    w.expect('Revolve Cut needs an axis')
    w.expect('menu_item "Horizontal axis"')
    assert 'handled:' in w.rc('ui', 'act', 'q=role=menu_item name="Horizontal axis"', 'press', 'wait=1')
    w.expect('Cut 1 cuts 360 degrees about Horizontal axis')
    exact_volume(w, before-groove(10, 9, 1.5))
    print('ok  8 Revolve Cut pressed first, then the sketch picked', flush=True)

# v0.34.1, the eighth by-hand session's sheave (demos/fixtures/v034-sheave.solid): the V
# groove's section on Front refers to the rim's face (Line 4, a projection) and has no
# centreline. Revolve Cut pressed in the open sketch takes the sheave as Extrude Cut would,
# asks for the axis and does not offer Line 4 as a centreline. By Pappus the V (8 wide, 5
# deep, its centroid at radius 115/3) removes 2 pi (115/3) 20 mm3.
sheave = out/'sheave.solid'
sheave.write_text((root/'demos/fixtures/v034-sheave.solid').read_text())
v_groove = 2*math.pi*(115/3)*20
with opened(sheave, 'sheave') as w:
    selected(w, 'Revolve 1')
    exact_volume(w, 61826.543)
    selected(w, 'Sketch 2')
    w.press('Edit Sketch')
    w.expect('Finish Sketch')
    w.press('Revolve Cut')
    w.expect('Revolve Cut needs an axis: Sketch 2 has no centreline')
    w.expect('menu_item "Horizontal axis"')
    assert re.findall(r'menu_item "([^"]*)"', w.ui()) == ['Vertical axis', 'Horizontal axis']
    assert 'handled:' in w.rc('ui', 'act', 'q=role=menu_item name="Horizontal axis"', 'press', 'wait=1')
    w.expect('Cut 1 cuts 360 degrees about Horizontal axis')
    exact_volume(w, 61826.543-v_groove)
    assert '57009.435' in w.ui()
    print(f'ok  8 the sheave groove in the open sketch: asked for its axis, removed {v_groove:.6f} mm³', flush=True)

    # The rim made 100 across: the groove, not tied to the rim, cuts the rim off the web.
    selected(w, 'Sketch 1')
    w.press('Edit Sketch')
    w.press('Diameter 4 = Ø80 mm')
    w.enter(2, '100')
    w.expect('Diameter 4 = Ø100 mm')
    w.press('Finish Sketch')
    selected(w, 'Cut 1')
    w.expect('The cut leaves the part in 2 pieces that do not touch')
    print('ok  8 rim 100 across: Cut 1 says the part is in 2 pieces', flush=True)
