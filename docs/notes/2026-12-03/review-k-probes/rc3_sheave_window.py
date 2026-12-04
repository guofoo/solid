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



def volume(w):
    def settled(tree):
        return re.search(r'\bvolume ([0-9.]+) mm3', tree) and 'checking exact geometry' not in tree
    tree = wait(w.ui, settled, 'a settled volume')
    return float(re.search(r'\bvolume ([0-9.]+) mm3', tree)[1])

sheave = out/'sheave-built.solid'
sheave.write_text((root/'docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid').read_text())
v_groove = 2*math.pi*(115/3)*20
with opened(sheave, 'sheave-built') as w:
    selected(w, 'Revolve 1'); r1 = volume(w)
    selected(w, 'Cut 1'); c1 = volume(w)
    print(f'SHEAVE Revolve 1 {r1:.3f}  Cut 1 {c1:.3f}  removed {r1-c1:.3f}  Pappus {v_groove:.3f}  diff {r1-c1-v_groove:.4f}', flush=True)
    selected(w, 'Sketch 1')
    w.press('Edit Sketch')
    w.press('Diameter 4 = Ø80 mm')
    w.enter(2, '100')
    w.expect('Diameter 4 = Ø100 mm')
    tree = w.ui()
    print('SHEAVE notices after the rim:', [l.strip() for l in tree.splitlines() if 'moved' in l or 'centreline' in l][:4], flush=True)
    w.press('Finish Sketch')
    selected(w, 'Revolve 1'); r1b = volume(w)
    selected(w, 'Cut 1'); c1b = volume(w)
    tree = w.ui()
    print(f'SHEAVE rim 100: Revolve 1 {r1b:.3f} Cut 1 {c1b:.3f} removed {r1b-c1b:.3f}; pieces notice: {"The cut leaves the part in 2 pieces that do not touch" in tree}', flush=True)
    print('SHEAVE Cut 1 lines:', [l.strip() for l in tree.splitlines() if 'piece' in l][:3], flush=True)
    w.frame('sheave-built-rim100')
