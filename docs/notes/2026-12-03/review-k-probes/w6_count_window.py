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


def status(ui):
    return [l.strip() for l in ui.splitlines() if re.search(r'static_text .* 11,\d+ ', l)]
def waiting(ui):
    return re.findall(r'button "([^"]*\(waiting for [^)]*\))"', ui)
def said(sts):
    for s in sts:
        m = re.search(r'(\d+) features? waits? for', s)
        if m: return int(m[1])
    return None
def settled(w):
    ui = w.rc('ui')
    if '(checking)' in ui or 'checking exact geometry' in ui: return None
    sts = status(ui)
    if said(sts) is None: return None
    return ui
import shutil
results = []
for case in ['direct', 'plane']:
    for run in range(5):
        p = out/f'{case}-{run}.solid'
        shutil.copy(out/f'{case}.solid', p)
        with opened(p, f'{case}-{run}') as w:
            for visit in ['open', 'rebuild']:
                if visit == 'rebuild':
                    w.rc('key', 'c=KeyB', 'ctrl=1', 'wait=1')
                ui = wait(lambda: settled(w), lambda x: x is not None, f'{case} {run} {visit}: settled status with a count')
                # read again twice: does the number stand once nothing is checking?
                reads = []
                for _ in range(3):
                    u = w.rc('ui')
                    reads.append((said(status(u)), len(waiting(u)), '(checking)' in u))
                n, rows = said(status(ui)), waiting(ui)
                print(f'COUNT {case} run {run} {visit}: status says {n}, tree waiting rows {len(rows)}; rereads {reads}; status {status(ui)[:1]}', flush=True)
                results.append((case, run, visit, n, len(rows), reads))
bad = [r for r in results if r[3] != r[4] or any(x[0] != x[1] for x in r[5])]
print('COUNT MISMATCHES', bad, flush=True)
