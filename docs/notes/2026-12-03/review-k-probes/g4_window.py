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

import shutil
def lines(ui): return [re.sub(r' \d+,\d+ \d+x\d+.*', '', l.strip()) for l in ui.splitlines() if re.search(r'static_text "[^"]*(mm3|mm2|Mass|checking|building)', l)]
for name, row in [('filleted', 'Fillet 1'), ('ball', 'Sphere 1'), ('mirrored', 'Mirror 1'), ('ring', 'Cut 1'), ('shell', 'Shell 1')]:
    p = out/f'{name}-run.solid'; shutil.copy(out/f'{name}.solid', p)
    with opened(p, name) as w:
        rows = re.findall(r'button "((?:Fillet|Sphere|Mirror|Cut|Shell|Part)[^"]*)"', w.ui())
        target = row if f'button "{row}"' in w.ui() else rows[-1]
        w.press(target)
        seen = []
        def settled():
            ui = w.ui(); l = lines(ui)
            if not seen or seen[-1] != l: seen.append(l)
            return 'checking exact geometry' not in ui and '"building"' not in ui and any('mm3' in x for x in l)
        wait(settled, lambda x: x, f'{name} settled')
        for l in w.ui().splitlines():
            pass
        print(f'WIN {name} ({target}): {len(seen)} states', flush=True)
        for s in seen: print('WIN    ', s, flush=True)
