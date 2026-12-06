# Review P (copied from review M's mw.py, root and output chosen by PROBE_ROOT and PROBE_TAG): a small driver for the hidden window. Always hidden, private data and lock folders.
import contextlib, json, os, re, subprocess, time
from pathlib import Path
ROOT = Path(os.environ.get('PROBE_ROOT', '/Users/edwardtan/git/solid-new/.worktrees/reviewA'))
OUT = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/x2out')/os.environ.get('PROBE_TAG', 'head')
APP = Path(os.environ['PROBE_APP']) if 'PROBE_APP' in os.environ else ROOT/'target/release/solid'; REMOTE = APP.parent/'solid-remote'
HANG = int(os.environ.get('PROBE_HANG','90'))  # review Q: probes wait 90 s, not the gate's 900
WORK = OUT/'work'
WORK.mkdir(parents=True, exist_ok=True)

def item(i, name, **kw):
    d = dict(id=i, name=name, position=[0.0, 0.0, 0.0], rotation=[0.0, 0.0, 0.0], color=[204, 176, 136], visible=True)
    d.update(kw); return d

def box(i, name, w=40., h=20., d=30., at=(0., 10., 0.)):
    return item(i, name, shape=dict(type='box', width=w, height=h, depth=d), position=list(at))

def write_doc(path, items, version=16):
    Path(path).write_text(json.dumps(dict(format='solid-document', version=version, units='mm',
        next_id=max(i['id'] for i in items)+1, items=items)))

class W:
    def rc(self, *a):
        r = subprocess.run([str(REMOTE), str(self.p.pid), *a], text=True, capture_output=True, timeout=HANG)
        if r.returncode: raise RuntimeError(a, r.stdout, r.stderr)
        return r.stdout
    def ui(self): return self.rc('ui')
    def until(self, what, fn):
        end = time.monotonic()+HANG
        while time.monotonic() < end:
            if self.p.poll() is not None: raise RuntimeError('exited', self.p.returncode)
            v = fn()
            if v: return v
            time.sleep(.06)
        raise AssertionError('gave up waiting for: '+what)
    def expect(self, s): return self.until(s, lambda: (lambda t: t if s in t else None)(self.ui()))
    def press(self, s):
        r = self.rc('ui', 'act', f'q=role=button name="{s}"', 'press', 'wait=1'); assert 'handled:' in r, (s, r); return r
    def pressp(self, prefix):
        t = self.ui()
        m = re.search(r'#([0-9a-f]+) button "(' + re.escape(prefix) + r'(?: \([^"]*\))?)"', t)
        assert m, ('no button', prefix)
        r = self.rc('ui', 'act', f'node={m[1]}', 'press', 'wait=1'); assert 'handled:' in r, (prefix, r); return m[2]
    def settled(self):
        return self.until('no row checking', lambda: '(checking)' not in self.ui() and 'checking exact' not in self.ui())
    def status(self):
        m = re.search(r'static_text "([^"]*)" 11,789', self.ui()); return m[1] if m else None
    def menu(self, s):
        self.expect(f'menu_item "{s}"')
        r = self.rc('ui', 'act', f'q=role=menu_item name="{s}"', 'press', 'wait=1'); assert 'handled:' in r, (s, r)
    def key(self, k, *mods): return self.rc('key', f'c={k}', *mods, 'wait=1')
    def canvas(self):
        n = self.rc('ui', 'find', 'role=canvas')
        return tuple(map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', n).groups()))
    def centre(self):
        x, y, w, h = self.canvas(); return x+w//2, y+h//2
    def click(self, x, y, shift=False):
        self.rc('mouse', 'k=move', f'x={x}', f'y={y}', 'wait=1')
        a = ['mouse', 'k=click', f'x={x}', f'y={y}']
        if shift: a.append('shift=1')
        self.rc(*a, 'wait=1')
    def texts(self, *words):
        return [l.strip()[:220] for l in self.ui().splitlines() if 'static_text' in l and (not words or any(x.lower() in l.lower() for x in words))]
    def buttons(self):
        return re.findall(r'button "([^"]*)"', self.ui())
    def title(self):
        m = re.search(r'window "([^"]*)"', self.ui()); return m[1] if m else ''
    def save(self):
        assert self.path.name in self.title() and 'Untitled' not in self.title(), ('refusing to Save: title', self.title())
        before = self.path.stat().st_mtime_ns if self.path.exists() else 0
        self.press('Save')
        self.until('saved '+str(self.path), lambda: self.path.exists() and self.path.stat().st_mtime_ns != before and 'Saved' in self.ui())
        return json.loads(Path(self.path).read_text())
    def names(self):
        return [i['name'] for i in json.loads(Path(self.path).read_text())['items']]
    def volume(self):
        m = re.search(r'\bvolume (?:about )?([0-9.]+) mm3', self.ui()); return m[1] if m else None
    def exact(self, desc='exact'):
        def ok():
            t = self.ui()
            m = re.search(r'\bvolume ([0-9.]+) mm3', t)
            return m[1] if m and 'checking exact' not in t and 'about' not in m[0] else None
        return self.until(desc, ok)

@contextlib.contextmanager
def opened(path, tag, data=None):
    w = W(); w.path = Path(path)
    env = {**os.environ, 'MAKEPAD_HIDE_WINDOWS': '1', 'MAKEPAD_WINDOW': '1320x820@1',
           'SOLID_DATA_DIR': str(OUT/'data'/(data or tag)), 'SOLID_LOCK_DIR': str(OUT/'locks'/(data or tag))}
    w.env = env
    with (WORK/(tag+'-app.log')).open('w') as log:
        w.p = subprocess.Popen([str(APP), '--remote', str(path)], env=env, stdout=log, stderr=log)
        try:
            def ready():
                try: return '3D view' in w.rc('ui')
                except RuntimeError: return False
            w.until('window ready', ready)
            if 'Could not open' in w.ui(): raise RuntimeError('did not open: '+str([l for l in w.ui().splitlines() if 'Could not' in l]))
            yield w
        finally:
            if w.p.poll() is None:
                try: w.rc('quit')
                except Exception as e: print('QUIT FAILED', e)
            print(tag, 'pid', w.p.pid, 'exited', w.p.wait(timeout=HANG), flush=True)
            assert str(w.p.pid) not in subprocess.run(['pgrep','-x','solid'], capture_output=True,text=True).stdout.split(), 'still running'
