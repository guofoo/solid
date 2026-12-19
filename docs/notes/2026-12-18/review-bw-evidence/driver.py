import os, sys, json, time, subprocess, shutil, re, hashlib
from pathlib import Path

TREE = Path('/Users/edwardtan/git/solid-new/.worktrees/new/trialD')
B = Path(os.environ.get('RVBIN', str(TREE / 'target/release')))
R = Path(__file__).resolve().parent
HANG = int((TREE / 'tools/gate/hang-seconds').read_text())
STAIR = TREE / 'docs/notes/2026-12-06/by-hand-12/parts/stair.solid'
GUIDE = TREE / 'docs/notes/2026-12-14/areawait1-handback-evidence/guide.solid.unchecked'
FORBIDDEN = {'Open', 'Import STEP', 'Save As', 'Export STL', 'Export STEP', 'New', 'Recent'}
LOG = R / 'windows.log'


def say(*a):
    line = ' '.join(str(x) for x in a)
    print(line, flush=True)
    with LOG.open('a') as f:
        f.write(line + '\n')


def wait(read, accept, what):
    deadline = time.monotonic() + HANG
    while True:
        v = read()
        if accept(v):
            return v
        if time.monotonic() >= deadline:
            raise AssertionError('waited ' + str(HANG) + ' s for ' + what)


def gone(pid):
    res = subprocess.run(['pgrep', '-x', 'solid'], text=True, capture_output=True)
    return str(pid) not in res.stdout.split()


class W:
    def __init__(self, name, src, width=1320, height=900, binary=None):
        self.bin = Path(binary) if binary else B
        self.run = R / 'w' / name
        assert not self.run.exists(), self.run
        self.run.mkdir(parents=True)
        for sub in ('data', 'locks'):
            (self.run / sub).mkdir()
        self.path = self.run / 'part.solid'
        if isinstance(src, (dict, list)):
            self.path.write_text(json.dumps(src))
        else:
            shutil.copyfile(src, self.path)
        env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW=f'{width}x{height}@1',
                   SOLID_DATA_DIR=str(self.run / 'data'), SOLID_LOCK_DIR=str(self.run / 'locks'),
                   MAKEPAD_CPU_CORES='4')
        self.sink = self.run / 'app.log'
        with self.sink.open('w') as f:
            self.p = subprocess.Popen([self.bin / 'solid', '--remote', str(self.path)], env=env, stdout=f, stderr=f)
        self.pid = self.p.pid
        try:
            wait(lambda: self.sink.read_text(errors='replace'), lambda t: f'[makepad-remote] pid={self.pid} ' in t, 'own remote pid')
        except BaseException:
            self.quit()
            raise
        say('START', name, 'pid', self.pid, 'width', width, 'bin', self.bin)

    def rc(self, *args):
        return subprocess.run([str(self.bin / 'solid-remote'), str(self.pid), *args], text=True, capture_output=True, timeout=HANG).stdout

    def quit(self):
        if self.p.poll() is None:
            self.rc('quit')
        code = self.p.wait(timeout=HANG)
        g = gone(self.pid)
        say('QUIT', self.run.name, 'pid', self.pid, 'exit', code, 'gone', g)
        assert g

    def __enter__(self):
        return self

    def __exit__(self, *a):
        self.quit()

    def nodes(self):
        j = json.loads(self.rc('ui', 'json=1'))
        self.full = [n for t in j.get('trees', []) for n in t['nodes']]
        return self.full

    def texts(self):
        return [(n['role'], n.get('path', ''), n.get('name') or n.get('text') or n.get('value'), n['bounds'], n.get('states', ''))
                for n in self.nodes()]

    def bar(self):
        ns = self.nodes()
        out = [n.get('name') or n.get('text') or n.get('value') for n in ns
               if n['role'] == 'static_text' and (n.get('path', '').endswith('.status') or n.get('path', '').endswith('sketch_status'))]
        return ' | '.join(out)

    def buttons(self):
        return [n.get('name') for n in self.nodes() if n['role'] == 'button']

    def fields(self):
        return [(n['id'], n.get('path'), n.get('value'), n.get('states')) for n in self.nodes() if n['role'] == 'text_field']

    def inside(self):
        return 'Finish Sketch' in self.buttons()

    def node(self, role, name):
        for n in self.nodes():
            if n['role'] == role and (n.get('name') or '').split(' (')[0] == name and n['bounds'][2] > 0:
                return n
        return None

    def centre(self, role, name):
        n = self.node(role, name)
        assert n, (role, name)
        x, y, w, h = n['bounds']
        return round(x + w / 2), round(y + h / 2)

    def press(self, name):
        assert name not in FORBIDDEN
        if name == 'Save':
            assert self.path.is_file()
        out = self.rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
        assert 'handled' in out, (name, out)
        return out

    def row(self, name):
        n = self.node('button', name)
        assert n, name
        out = self.rc('ui', 'act', f'node={n["id"]}', 'press', 'wait=1')
        return out

    def mouse(self, k, x, y, *extra):
        return self.rc('mouse', f'k={k}', f'x={x}', f'y={y}', *extra, 'wait=1')

    def key(self, c, *extra):
        return self.rc('key', f'c={c}', *extra, 'wait=1')

    def text(self, t):
        return self.rc('key', f't={t}', 'wait=1')

    def grab(self, label):
        self.rc('grab', 'out=' + str(self.run / (label + '.png')))

    def dump(self, label):
        ns = self.nodes()
        (self.run / (label + '.json')).write_text(json.dumps(ns, ensure_ascii=False))
        b = self.bar()
        say(label, 'inside' if self.inside() else 'part', 'BAR:', b, 'FIELDS:', [(f[1].split('.')[-1] if f[1] else '', f[2]) for f in self.fields() if f[2]])
        return b

    def settled_tree(self):
        def ok(ns):
            t = json.dumps(ns)
            return all(x not in t for x in ('(checking)', 'checking exact geometry', 'still being built', 'Building Fillet', 'Checking its edges'))
        wait(self.nodes, lambda ns: any(n.get('name') in ('Extrude 1', 'Box 1') for n in ns), 'tree rows')
        return wait(self.nodes, ok, 'settled tree')

    def save_doc(self):
        self.press('Save')
        wait(self.bar, lambda b: 'Saving' not in b and 'Saved' in b, 'Saved')
        return json.loads(self.path.read_bytes())


def sketch_of(doc, name):
    return next(i for i in doc['items'] if i['name'] == name)['sketch']


def digest(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def counts(w):
    j = json.loads(w.rc('uicounts'))
    return j


def worker_ns(w):
    j = counts(w)
    return j['process_cpu_ns'] - j['cpu_ns'] - j.get('served_cpu_ns', 0)


def worker_done(w, base, least=2.0e9):
    prev = [worker_ns(w) - base]
    def read():
        w.nodes()
        now = worker_ns(w) - base
        d = now - prev[0]
        prev[0] = now
        return (now, d)
    v = wait(read, lambda v: v[0] > least and v[1] < 2.0e7, 'worker CPU flat after ' + str(least / 1e9) + ' s')
    return v[0]


def readout(w):
    return [n.get('name') for n in w.nodes() if n['role'] == 'static_text' and 'property' in n.get('path', '') and (('area' in (n.get('name') or '')) or 'updating' in (n.get('name') or ''))]


def request(w, name='Sketch 4'):
    w.row(name)
    base = worker_ns(w)
    w.press('Edit Sketch')
    return base


def outcome(w):
    # Wait until the request has ended one way or the other.
    def r():
        b = w.bar()
        return (w.inside(), b)
    return wait(r, lambda v: v[0] or 'Checking support edges' not in v[1], 'editor or the end of the request')
