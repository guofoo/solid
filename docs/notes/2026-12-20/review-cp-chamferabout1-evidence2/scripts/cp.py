# Review CP's window driver (adapted from review CM's): hidden, private windows, ended only with the remote client's quit.
import os, sys, re, json, subprocess as sp, time, shutil, pathlib, traceback, contextlib
P = pathlib.Path
ROOT = P('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/second')
TREE = P(os.environ.get('TREE', str(ROOT / 'trial')))
REV = TREE.name
APP = TREE / 'target/release/solid'
RC = TREE / 'target/release/solid-remote'
H = int((TREE / 'tools/gate/hang-seconds').read_text())
WIN = ROOT / 'win'
FORBIDDEN = {'Open', 'Import STEP', 'Save As', 'Export STL', 'Export STEP', 'New', 'Recent', 'Open…', 'Save As…'}


def until(read, check, what, limit=None):
    end = time.monotonic() + (limit or H)
    v = None
    while time.monotonic() < end:
        v = read()
        if check(v):
            return v
    raise Exception('waited for ' + what + ': ' + str(v)[:300])


class Window:
    def __init__(self, tag, source):
        self.tag = REV + '-' + tag
        self.root = WIN / self.tag
        if self.root.exists():
            shutil.rmtree(self.root)
        self.root.mkdir(parents=True)
        self.path = self.root / 'part.solid'
        if isinstance(source, (dict,)):
            self.path.write_text(json.dumps(source))
        elif isinstance(source, str) and source.startswith('{'):
            self.path.write_text(source)
        elif source:
            shutil.copyfile(source, self.path)
        self.log = (self.root / 'steps.jsonl').open('w')
        out = self.root / 'app.out'
        self.out = out
        env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1',
                   SOLID_DATA_DIR=str(self.root / 'data'), SOLID_LOCK_DIR=str(self.root / 'locks'))
        self.proc = sp.Popen([str(APP), '--remote', str(self.path)], env=env,
                             stdout=out.open('w'), stderr=sp.STDOUT, cwd=str(self.root))
        self.pid = str(self.proc.pid)
        until(out.read_text, lambda s: '[makepad-remote] pid=' + self.pid in s, 'remote pid line')

    def rc(self, *args):
        r = sp.run([str(RC), self.pid, *args], capture_output=True, text=True)
        s = r.stdout + r.stderr
        print(json.dumps([args, s[:3000]]), file=self.log, flush=True)
        return s

    def quit(self):
        reply = self.rc('quit')
        code = self.proc.wait(timeout=H)
        check = sp.run(['/usr/bin/pgrep', '-x', 'solid'], capture_output=True, text=True)
        gone = self.pid not in check.stdout.split()
        with (ROOT / 'quits.txt').open('a') as f:
            print(self.tag, self.pid, code, gone, repr(reply.strip()[:80]), file=f)
        assert gone and code == 0, (gone, code)

    def tree(self):
        return self.rc('ui')

    def nodes(self):
        return json.loads(self.rc('ui', 'json=1'))['trees'][0]['nodes']

    def click(self, x, y, dbl=False):
        return self.rc('mouse', 'k=' + ('dblclick' if dbl else 'click'), f'x={x}', f'y={y}', 'wait=1')

    def key(self, name, *args):
        return self.rc('key', 'c=' + name, *args, 'wait=1')

    def button(self, name, ns=None, prefix=False):
        assert name not in FORBIDDEN, name
        for n in ns or self.nodes():
            nm = n.get('name') or ''
            if n['role'] == 'button' and (nm == name or (prefix and nm.startswith(name))) and n['bounds'][2] > 0 and 'offscreen' not in n['states']:
                assert nm not in FORBIDDEN, nm
                return n
        raise Exception('button missing ' + name)

    def hit(self, node, dbl=False):
        x, y, a, b = node['bounds']
        return self.click(round(x + a / 2, 2), round(y + b / 2, 2), dbl=dbl)

    def press(self, name, prefix=False):
        ns = self.nodes()
        try:
            n = self.button(name, ns)
        except Exception:
            n = self.button(name + ' (', ns, prefix=True)
        return self.hit(n)

    def act(self, name):
        assert name not in FORBIDDEN, name
        before = self.bar()
        r = self.rc('ui', 'act', 'q=role=button name="' + name + '"', 'press', 'wait=1')
        assert 'handled' in r, r
        if name in ('Undo', 'Redo'):
            until(self.bar, lambda b: b != before, name + ' answered', limit=60)
        self.settled()
        return r

    def check(self, name):
        t = self.tree()
        m = re.search(r'check_box "' + re.escape(name) + r'" (on|off)', t)
        return m and m[1]

    def toggle(self, name, want):
        cur = self.check(name)
        assert cur in ('on', 'off'), (name, cur)
        if cur == want:
            return False
        self.rc('ui', 'act', 'q=role=check_box name="' + name + '"', 'toggle', 'wait=1')
        until(lambda: self.check(name), lambda v: v == want, name + ' ' + want)
        return True

    def settled(self):
        return until(lambda: self.rc('settled'), lambda s: '"settled":true' in s, 'settled')

    def bar(self):
        return json.loads(self.rc('ui', 'find', 'path=status', 'json=1'))['trees'][0]['nodes'][0]['text']

    def save(self, name='saved'):
        # Review CP: never Save a window whose document did not open from its path.
        t = self.tree()
        assert 'part.solid - Solid' in t and 'Could not open' not in self.bar(), 'refusing to Save: document has no path'
        m0 = self.path.stat().st_mtime_ns if self.path.exists() else 0
        self.act('Save')
        until(lambda: (self.path.stat().st_mtime_ns if self.path.exists() else 0, self.bar()), lambda v: v[0] != m0 and v[1].startswith('Saved'), 'save written')
        self.settled()
        shutil.copyfile(self.path, self.root / (name + '.json'))
        return self.path.read_bytes()


@contextlib.contextmanager
def session(tag, source):
    w = Window(tag, source)
    try:
        until(lambda: w.rc('ui', 'json=1'), lambda t: '3D view' in t, 'canvas')
        w.settled()
        yield w
    finally:
        w.quit()


RESULTS = ROOT / 'results.tsv'


def record(*cols):
    with RESULTS.open('a') as f:
        print('\t'.join(str(c) for c in (REV,) + cols), file=f, flush=True)
    print('R', REV, *cols, flush=True)


def exact_props(w, row=None):
    """Select `row` (a tree button name or prefix), wait for the exact body, return volume, centre,
    row names and the property texts."""
    if row:
        try:
            w.press(row)
        except Exception:
            w.press(row, prefix=True)
    w.settled()
    t = until(w.tree, lambda t: 'checking exact' not in t and 'being built' not in t, 'exact body')
    vol = re.search(r'volume ([0-9.\-]+) mm3', t)
    cen = re.search(r'centre \(([^)]*)\)', t)
    rows = re.findall(r'button "([^"]*)" focusable 7\d,', t) + re.findall(r'button "([^"]*)" focusable 8\d,', t)
    texts = [m for m in re.findall(r'static_text "([^"]*)" 10[89]\d,', t)]
    failed = [r for r in rows if 'failed' in r]
    return dict(vol=float(vol[1]) if vol else None, centre=cen[1] if cen else None, rows=rows,
                failed=failed, texts=texts, bar=w.bar())


def field_after(w, label):
    ns = w.nodes()
    for i, n in enumerate(ns):
        if n.get('role') == 'static_text' and (n.get('text') == label or n.get('name') == label):
            for m in ns[i + 1:i + 4]:
                if m.get('role') == 'text_field':
                    return m
    raise Exception('no field after ' + label)


def enter(w, label, text):
    node = field_after(w, label)
    w.hit(node)
    w.key('KeyA', 'logo=1')
    w.rc('key', 't=' + text, 'wait=1')
    j = json.loads(w.rc('ui', 'find', 'node=' + node['id'], 'json=1'))['trees'][0]['nodes'][0]['value']
    assert j == text, (label, j, text)
    w.key('ReturnKey')
    w.settled()
    return w.bar()
