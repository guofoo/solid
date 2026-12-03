# Review H window driver (after demos/v0.33.sh). Hidden window, private folders.
import contextlib, json, os, re, subprocess, time, shutil
from pathlib import Path
SCR = Path('/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewH')
ROOT = Path('/Users/edwardtan/git/solid-new/.worktrees/reviewB')
APP = Path(os.environ.get('SOLID_APP', ROOT / 'target/release/solid'))
REMOTE = ROOT / 'target/release/solid-remote'
HANG = int((ROOT / 'tools/gate/hang-seconds').read_text())
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x900@1',
           SOLID_DATA_DIR=str(SCR / 'data'), SOLID_LOCK_DIR=str(SCR / 'locks'))

def wait(read, accept, description, seconds=HANG):
    deadline = time.monotonic() + seconds
    while True:
        value = read()
        if accept(value): return value
        if time.monotonic() >= deadline: raise AssertionError(f'{description}: {str(value)[-3000:]}')
        time.sleep(.06)

class Window:
    def remote(self, *args):
        return subprocess.run([REMOTE, str(self.process.pid), *args], text=True, capture_output=True, timeout=HANG)
    def rc(self, *args):
        r = self.remote(*args); r.check_returncode(); return r.stdout
    def ui(self): return self.rc('ui')
    def status(self):
        m = re.findall(r'label "([^"]*)"', self.ui())
        return m
    def expect(self, text): return wait(self.ui, lambda t: text in t, text)
    def press(self, name, role='button', action='press'):
        self.expect(f'{role} "{name}"')
        out = self.rc('ui', 'act', f'q=role={role} name="{name}"', action, 'wait=1')
        assert 'handled:' in out, (name, out)
    def key(self, name, *mods):
        self.rc('key', f'c={name}', *mods, 'wait=1')
    def select(self, name):
        self.press(name); self.expect(f'text_field ="{name}"')
    def choice(self, button, entry):
        self.press(button); self.press(entry, 'menu_item')
    def fields(self):
        return re.findall(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', self.rc('ui', 'find', 'role=text_field'))
    def field(self, index, text, enter=False):
        node = self.rc('ui', 'find', 'role=text_field', f'nth={index}')
        m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
        assert m, node
        assert 'handled:' in self.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}')
        if enter: self.key('ReturnKey')
    def canvas(self):
        node = self.rc('ui', 'find', 'role=canvas')
        return tuple(map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups()))
    def point(self, u, v, kinds=('move', 'click'), extra=()):
        x, y, w, h = self.canvas(); s = min(w, h) / 200
        at = (f'x={round(x + w/2 + u*s)}', f'y={round(y + h/2 - v*s)}')
        for k in kinds: self.rc('mouse', f'k={k}', *at, *extra, 'wait=1')
    def frame(self, name):
        p = SCR / 'out' / (name + '.png'); self.rc('grab', f'out={p}'); return p
    def save(self):
        self.press('Save'); self.expect('Saved ' + str(self.path)); return json.loads(self.path.read_text())
    def idle(self):
        return wait(self.ui, lambda t: 'checking' not in t and 'being built' not in t and 'building' not in t, 'idle')
    def volume_now(self):
        t = self.ui(); m = re.search(r'volume (about )?([0-9.,]+) mm3', t)
        return (m[2].replace(',', ''), bool(m[1])) if m else None

@contextlib.contextmanager
def opened(path, label=None):
    w = Window(); w.path = Path(path); label = label or w.path.stem
    log = SCR / 'out' / (label + '.log')
    with log.open('w') as sink:
        w.process = subprocess.Popen([APP, '--remote', str(w.path)], env=env, stdout=sink, stderr=sink)
        def ready():
            if w.process.poll() is not None: raise AssertionError(f'{label} exited during launch')
            return w.remote('ui')
        try:
            wait(ready, lambda r: r.returncode == 0 and '3D view' in r.stdout, label)
            yield w
        finally:
            if w.process.poll() is None:
                w.rc('quit'); w.process.wait(timeout=HANG)
            print('exit code', w.process.poll(), flush=True)

def copy(src, name):
    dst = SCR / 'out' / name; shutil.copy(src, dst); return dst

K = 838 / 838 * 5.62 / 3.69  # Top view after open: mm to point() units
def st(t): return re.findall(r'static_text "([^"]*)" 11,869', t)
def rows(t): return re.findall(r'button "([^"]*)" focusable (?:54|70|86|102),', t)
def mm(w, x, z, **kw): w.point(K * x, -K * z, **kw)
def show(w, label):
    w.idle(); t = w.ui()
    v = re.findall(r'volume [^"]*', t); a = 'Apply' in t
    print(f'{label}: status={st(t)} rows={rows(t)} vol={v} apply={a}', flush=True)
    return t
