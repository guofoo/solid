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
def heads(ui): return re.findall(r'button "((?:Part \d+|Peg[^"]*|Box[^"]*|Cylinder[^"]*|Intersect[^"]*))"', ui)
def status(ui): return [l.strip() for l in ui.splitlines() if re.search(r'static_text .* 11,\d+ ', l)]
# Case 1: rename Part 1 to Part 2, then a Cylinder.
p = out/'heads.solid'; shutil.copy(out/'onebox.solid', p)
with opened(p, 'heads') as w:
    w.press('Part 1'); w.field(0, 'Part 1'); w.enter(0, 'Part 2'); w.expect('button "Part 2"')
    w.press('Cylinder'); w.expect('Cylinder 1')
    ui = w.ui(); print('HEAD1 after Cylinder', heads(ui), ui.count('button "Part 2"'), status(ui)[:1], flush=True)
    w.press('Save'); w.expect('Saved')
    w.press('Undo'); ui = w.ui(); print('HEAD1 Undo', heads(ui), flush=True)
    w.press('Redo'); ui = w.ui(); print('HEAD1 Redo', heads(ui), ui.count('button "Part 2"'), flush=True)
with opened(p, 'heads-reopen') as w:
    ui = w.ui(); print('HEAD1 reopened', heads(ui), ui.count('button "Part 2"'), flush=True)
# Case 2: Intersect of Box and Peg, headed Peg; remove the Intersect.
p = out/'peg-run.solid'; shutil.copy(out/'peg.solid', p)
with opened(p, 'peg') as w:
    ui = w.ui(); print('HEAD2 opened', heads(ui), flush=True)
    w.press('Intersect 1'); w.press('Delete')
    w.expect('came back beside')
    ui = w.ui(); print('HEAD2 after Delete', heads(ui), status(ui), flush=True)
    w.press('Save'); w.expect('Saved')
    w.press('Undo'); ui = w.ui(); print('HEAD2 Undo', heads(ui), status(ui)[:1], flush=True)
    w.press('Redo'); ui = w.ui(); print('HEAD2 Redo', heads(ui), status(ui)[:1], flush=True)
with opened(p, 'peg-reopen') as w:
    ui = w.ui(); print('HEAD2 reopened', heads(ui), status(ui)[:1], flush=True)
