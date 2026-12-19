"""fieldundo1 stage 1: hidden private windows, ended by remote quit. Every field text read whole (json=1).
Adapted from review BV's bv.py/replay4.py (docs/notes/2026-12-18/review-bv-evidence)."""
from pathlib import Path
import os, sys, shutil, subprocess as sp, json, re, traceback, contextlib, hashlib
HERE = Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1')
sys.path.insert(0, str(HERE))
import r
W_ROOT = HERE / 'w'
FIX = HERE / 'fixtures'
COUNT = HERE / 'windows.tsv'
OUT = HERE / 'windows-cells.tsv'


def sha(b):
    return hashlib.sha256(b).hexdigest()[:16]


def out(line):
    print(line, flush=True)
    with OUT.open('a') as f:
        print(line, file=f)


class Window(r.W):
    def row(self, name):
        self.row_click(name, True)
        self.quiet()

    def title(self):
        return next((n.get('text') or '' for n in self.texts() if n['path'].endswith('.label')), '')

    def dirty(self):
        return ' * ' in self.title()

    def save(self, tag):
        self.quiet()
        m0 = os.stat(self.doc).st_mtime_ns if self.doc.exists() else 0
        self.press('Save')
        r.until(lambda: self.doc.exists() and os.stat(self.doc).st_mtime_ns != m0 and re.search('Saved |Cannot save|already saved', self.status(), re.I) and not self.dirty(), 'save for ' + tag)
        self.quiet()
        b = self.doc.read_bytes()
        (self.folder / (tag + '.solid.bytes')).write_bytes(b)
        return b

    def field(self, k):
        return next(n for n in self.fields() if n['path'].endswith('.' + k))

    def read(self, k):
        f = self.field(k)
        return f.get('value') or f.get('text') or ''

    def clickfield(self, k):
        x, y, a, b = self.field(k)['bounds']
        self.click(int(x + a / 2), int(y + b / 2))

    def selall(self):
        self.key('KeyA', 'logo=1')

    def text(self, t):
        return self.rc('text', 't=' + t, 'wait=1')

    def replace(self, k, v):
        self.selall()
        self.text(v)
        got = self.read(k)
        assert got == v, (k, got, v)

    def undo(self):
        self.key('KeyZ', 'logo=1')

    def redo(self):
        self.key('KeyZ', 'logo=1', 'shift=1')

    def snap(self, tag):
        ns = self.nodes()
        (self.folder / (tag + '.json')).write_text(json.dumps(ns, ensure_ascii=False))


@contextlib.contextmanager
def window(name, src, width=1320):
    folder = W_ROOT / name
    if folder.exists():
        shutil.rmtree(folder)
    (folder / 'data').mkdir(parents=True)
    (folder / 'locks').mkdir()
    doc = folder / 'case.solid'
    shutil.copyfile(src, doc)
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', SOLID_DATA_DIR=str(folder / 'data'), SOLID_LOCK_DIR=str(folder / 'locks'))
    with (folder / 'app.log').open('w') as f:
        p = sp.Popen([str(r.BIN / 'solid'), '--remote', str(doc)], env=env, cwd=folder, stdout=f, stderr=sp.STDOUT)
    w = Window(p.pid)
    w.folder = folder
    w.doc = doc
    try:
        r.until(lambda: p.poll() is not None or f'pid={p.pid} ' in (folder / 'app.log').read_text(), 'remote pid')
        r.until(lambda: '3D view' in str(w.nodes()), 'view')
        w.resize(width)
        w.quiet()
        yield w
    finally:
        if p.poll() is None:
            w.rc('quit')
        p.wait(timeout=r.HANG)
        gone = str(p.pid) not in sp.run(['/usr/bin/pgrep', '-x', 'solid'], text=True, capture_output=True).stdout.split()
        with COUNT.open('a') as f:
            print(folder.name, p.pid, 'quit', p.returncode, 'gone' if gone else 'NOT-GONE', file=f)
        assert gone and p.returncode == 0


def vol(w):
    return [n.get('text') for n in w.texts() if n['path'].endswith('measure')]


def angle_of(b):
    return json.loads(b)['items'][1]['pattern']['angle']


def count_of(b):
    return json.loads(b)['items'][1]['pattern']['count']


def positions(b):
    return [i['position'][0] for i in json.loads(b)['items']]


def name_of(b):
    return json.loads(b)['items'][0]['name']


def hole_d(b):
    return json.loads(b)['items'][4]['hole']['diameter']


def dim_of(b):
    cons = json.loads(b)['items'][0]['sketch']['constraints']
    return cons[0]['value'] if cons[0]['type'] == 'diameter' else next(c['value'] for c in cons if c['type'] == 'length')


def sketch_setup(label):
    def go(w):
        w.row('Sketch 1'); w.press('Edit Sketch'); w.quiet(); w.press(label, True); w.quiet()
    return go


def row_setup(name, wait=None):
    def go(w):
        w.row(name)
        if wait:
            r.until(lambda: wait in str(w.nodes()), wait)
    return go


# Field set-ups: (fixture, setup, key, how to edit, value reader)
KINDS = {
    'angle': (FIX / 'angle.solid', row_setup('Circular Pattern 1', '48000 mm3'), 'param4', ('replace', '11'), angle_of),
    'count': (FIX / 'angle.solid', row_setup('Circular Pattern 1', '48000 mm3'), 'param5', ('replace', '5'), count_of),
    'posx': (FIX / 'two.solid', row_setup('Box 1'), 'pos_x', ('rightback', None), positions),
    'name': (FIX / 'two.solid', row_setup('Box 1'), 'name', ('replace', 'Plate'), name_of),
    'hole': (FIX / 'hole.solid', row_setup('Hole 1'), 'param0', ('rightback', None), hole_d),
    'length': (FIX / 'length.solid', sketch_setup('Length 1 ='), 'param0', ('rightback', None), dim_of),
    'diameter': (FIX / 'many.solid', sketch_setup('Diameter 1 ='), 'param0', ('rightback', None), dim_of),
}


def edit(w, key, how):
    kind, v = how
    if kind == 'replace':
        w.replace(key, v)
    else:
        w.selall(); w.key('ArrowRight'); w.key('Backspace')
    return w.read(key)


def leave(w, key, exit_):
    if exit_ == 'Return':
        w.key('ReturnKey')
    elif exit_ == 'Tab':
        w.key('Tab')
    elif exit_ == 'Escape':
        w.key('Escape')
    elif exit_ == 'Click':
        w.clickfield('name' if key != 'name' else 'pos_y')
    elif exit_ == 'CmdS':
        w.key('KeyS', 'logo=1')
    w.quiet()


def come_back(w, key, exit_):
    if exit_ == 'Tab':
        w.key('Tab', 'shift=1')
    else:
        w.clickfield(key)
    w.quiet()


def cell(kind, exit_, after, nxt='Return'):
    fix, setup, key, how, reader = KINDS[kind]
    name = f'{kind}-{exit_}-{after}-{nxt}'
    with window(name, fix) as w:
        setup(w)
        start = w.save('start')
        shown0 = w.read(key)
        w.clickfield(key)
        typed = edit(w, key, how)
        leave(w, key, exit_)
        status1 = w.status()
        given = w.read(key)
        come_back(w, key, exit_)
        seq = []
        if after == 'undo1':
            w.undo(); seq.append(w.read(key))
        elif after == 'undoall':
            for _ in range(8):
                w.undo(); t = w.read(key); seq.append(t)
                if len(seq) > 1 and seq[-1] == seq[-2]:
                    break
        elif after == 'undo-redo':
            w.undo(); seq.append(w.read(key)); w.redo(); seq.append(w.read(key))
        elif after == 'none':
            pass
        w.quiet()
        shown = w.read(key)
        w.snap('before-next-exit')
        leave(w, key, nxt)
        status = w.status()
        final = w.save('final') if w.dirty() else w.doc.read_bytes()
        v0, v2 = reader(start), reader(final)
        # Nothing is typed in the return visit: the lawful outcomes are the write of the first
        # exit (the field's given text), or the document's own Undo of it (v0 exactly).
        if shown == given:
            verdict = 'no-second-write' if v2 != v0 or str(v2) == given else 'CHECK'
        elif v2 == v0:
            verdict = 'RESTORES-OLD-EXACT'
        else:
            verdict = 'WRITES-UNTYPED'
        out('\t'.join(map(str, ['window', kind, exit_, after, nxt, repr(shown0), repr(typed), repr(given), ' > '.join(map(repr, seq)) or '-', repr(shown), repr(v0), repr(status1[:60]), repr(v2), verdict, vol(w), status[:90]])))


if __name__ == '__main__':
    which = sys.argv[1:]
    bad = []
    cases = []
    for spec in which:
        cases.append(tuple(spec.split(':')))
    for c in cases:
        try:
            cell(*c)
        except Exception:
            traceback.print_exc()
            bad.append(c)
    print('cases', len(cases), 'errors', bad, flush=True)
