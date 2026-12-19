"""Review BV's harness: one hidden, private window per case, ended by remote quit.
Built on review BT's r.py/drive.py (borrowed, adapted). Every text read whole (json=1)."""
from pathlib import Path
import os, sys, shutil, subprocess as sp, json, re, traceback, contextlib, hashlib
HERE = Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bv')
os.environ.setdefault('REVIEW_APP_DIR', '/Users/edwardtan/git/solid-new/.worktrees/new/port1/target/release')
sys.path.insert(0, str(HERE))
import r
W_ROOT = HERE / 'w'
TREE = Path('/Users/edwardtan/git/solid-new/.worktrees/new/port1')
MAINBIN = Path('/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/main/target/release')
FIX = HERE / 'fixtures'
BOX = TREE / 'app/src/finish/reach_parts/box.solid'


def sha(b):
    return hashlib.sha256(b).hexdigest()[:16]


class Window(r.W):
    def snap(self, tag, quiet=True):
        if quiet:
            self.quiet()
        ns = self.nodes()
        (self.folder / (tag + '.json')).write_text(json.dumps(ns, ensure_ascii=False))
        d = {n['path'].split('.')[-1]: n.get('value') or n.get('text') or '' for n in ns if n['role'] == 'text_field'}
        texts = [n['text'] for n in ns if n['role'] == 'static_text' and (('property_scroll' in n['path']) or n['path'].endswith('status_line.status')) and n.get('text')]
        print(self.folder.name, tag, d, ' | '.join(texts), flush=True)
        return d

    def row(self, name):
        self.row_click(name, True)
        self.quiet()

    def title(self):
        return next((n.get('text') or '' for n in self.texts() if n['path'].endswith('.label')), '')

    def dirty(self):
        return ' * ' in self.title()

    def save(self, tag, before=None):
        self.quiet()
        self.was_dirty = self.dirty()
        m0 = os.stat(self.doc).st_mtime_ns
        self.press('Save')
        r.until(lambda: os.stat(self.doc).st_mtime_ns != m0 and re.search('Saved |Cannot save|already saved', self.status(), re.I) and not self.dirty(), 'save for ' + tag)
        self.quiet()
        b = self.doc.read_bytes()
        (self.folder / (tag + '.solid')).write_bytes(b)
        print('SAVE', tag, 'dirty_before=' + str(self.was_dirty), len(b), sha(b), self.status()[:160], flush=True)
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

    def front(self):
        self.press('Front'); self.press('Fit'); self.quiet()

    def frame(self, tag):
        self.rc('grab', 'out=' + str(self.folder / (tag + '.png')))


COUNT = HERE / 'windows.tsv'


@contextlib.contextmanager
def window(name, src, width=1320, main=False):
    folder = W_ROOT / ('main-' + name if main else name)
    if folder.exists():
        shutil.rmtree(folder)
    (folder / 'data').mkdir(parents=True)
    (folder / 'locks').mkdir()
    doc = folder / 'case.solid'
    shutil.copyfile(src, doc)
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', SOLID_DATA_DIR=str(folder / 'data'), SOLID_LOCK_DIR=str(folder / 'locks'))
    with (folder / 'app.log').open('w') as f:
        p = sp.Popen([str((MAINBIN if main else r.BIN) / 'solid'), '--remote', str(doc)], env=env, cwd=folder, stdout=f, stderr=sp.STDOUT)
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


def batch(cases):
    bad = []
    for fn, args in cases:
        try:
            fn(*args)
        except Exception:
            traceback.print_exc()
            bad.append((fn.__name__, args))
    print('cases', len(cases), 'errors', bad, flush=True)
    if bad:
        sys.exit(1)
