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
def node(w, value_label):
    # the text_field that follows the static_text caption `value_label`
    ui = w.ui().splitlines()
    for i, l in enumerate(ui):
        if re.search(rf'static_text "{re.escape(value_label)}" 1083,', l):
            for m in ui[i+1:i+4]:
                f = re.search(r'#([0-9a-f]+) text_field(?: ="([^"]*)")?', m)
                if f: return f[1], f[2] or ''
    raise AssertionError(f'no field {value_label}')
def typein(w, caption, text):
    n, old = node(w, caption)
    assert 'handled:' in w.rc('ui', 'type', f'node={n}', f't={text}', 'from=0', f'to={len(old)}')
    return n
def shown(w, caption): return node(w, caption)[1]
def item(path, name):
    d = json.loads(Path(path).read_text())
    it = next(i for i in d['items'] if i['name'] == name)
    return {k: v for k, v in it.items() if k not in ('pick_names', 'sketch', 'color', 'position', 'rotation', 'visible', 'name', 'id')}
def save(w):
    w.press('Save'); w.expect('Saved')
def toggle(w, name):
    assert 'handled:' in w.rc('ui', 'act', f'q=role=check_box name="{name}"', 'toggle', 'wait=1'), name
def settle(w):
    wait(w.ui, lambda t: 'checking exact geometry' not in t and '"building"' not in t and '(checking)' not in t, 'settled')
run_no = [0]
def case(label, row, caption, text, act, entry='Return'):
    run_no[0] += 1
    p = out/f'case{run_no[0]}.solid'; shutil.copy(out/'bracket.solid', p)
    with opened(p, f'case{run_no[0]}') as w:
        settle(w)
        w.press(row)
        before = shown(w, caption)
        typein(w, caption, text)
        what = act(w)
        after = shown(w, caption)
        w.rc('key', 'c=ReturnKey', 'wait=1')
        settle(w)
        st = [l.strip() for l in w.ui().splitlines() if re.search(r'static_text .* 11,\d+ ', l)][:1]
        save(w)
        print(f'PAIR {label}: field {before!r} -> typed {text!r} -> after control {after!r}; {what}; status {st}; file {item(p, row)}', flush=True)
def choose(button, pick_index=1):
    def act(w):
        w.press(button)
        w.expect('menu_item')
        items = re.findall(r'menu_item "([^"]*)"', w.ui())
        name = items[pick_index] if len(items) > pick_index else items[0]
        assert 'handled:' in w.rc('ui', 'act', f'q=role=menu_item name="{name}"', 'press', 'wait=1')
        return f'chose {name!r} of {items}'
    return act
def tog(name):
    def act(w):
        toggle(w, name); return f'toggled {name}'
    return act

def late(label, row, caption, text, key):
    run_no[0] += 1
    p = out/f'late{run_no[0]}.solid'; shutil.copy(out/'bracket.solid', p)
    with opened(p, f'late{run_no[0]}') as w:
        w.press(row)
        ui = w.ui()
        busy = 'checking exact geometry' in ui or '"building"' in ui or '(checking)' in ui
        typein(w, caption, text)
        settle(w)
        after = shown(w, caption)
        w.rc('key', 'c=ReturnKey', 'wait=1')
        settle(w)
        save(w)
        got = item(p, row)
        print(f'LATE {label}: busy when typed {busy}; field after answers {after!r}; file {key}={eval(key, {}, {"f": got})}', flush=True)
for _ in range(10): late('Extrude draft while exact checks', 'Extrude 1', 'Draft', '1', "f['extrude']['draft']")
for _ in range(10): late('Hole diameter while building', 'Hole 1', 'Diameter', '7', "f['hole']['diameter']")
for _ in range(10): late('Mirror offset while checking', 'Mirror 1', 'Offset', '2', "f['mirror']['offset']")
