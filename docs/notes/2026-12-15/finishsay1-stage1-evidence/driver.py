"""Adapted from review BL's hidden-window driver. Every window: private data, locks and a copy of
the part; ended with the remote client's quit, then checked gone with pgrep."""
import subprocess as sp, time, re, os, shutil, json, sys
from pathlib import Path
from contextlib import contextmanager

TREE = Path('/Users/edwardtan/git/solid-new/.worktrees/new/port1')
REPORT = Path(__file__).parent
PARTS = REPORT / 'parts'
BIN = TREE / 'target/release'
HANG = int((TREE / 'tools/gate/hang-seconds').read_text())
BUSY = re.compile(r'checking exact|building|updating|solving|preparing|\(checking\)|Checking|Saving', re.I)


def until(func, what):
    deadline = time.monotonic() + HANG
    while time.monotonic() < deadline:
        r = func()
        if r:
            return r
    raise AssertionError('waiting for ' + what)


class W:
    def __init__(self, folder, proc, name):
        self.folder, self.proc, self.name = folder, proc, name
        self.log = (folder / 'trace.txt').open('a')

    def rc(self, *args):
        p = sp.run([str(BIN / 'solid-remote'), str(self.proc.pid), *args], text=True, capture_output=True, timeout=HANG)
        out = p.stdout + p.stderr
        print('>>', args, out[:100].replace('\n', ' '), file=self.log, flush=True)
        if p.returncode and args[0] != 'quit':
            raise ValueError(f'{args}: {out}')
        return out

    def nodes(self, role=None):
        args = ['ui', 'find', 'json=1'] + ([f'role={role}'] if role else [])
        out = self.rc(*args)
        data = json.loads(out.strip().splitlines()[0]) if out.strip().startswith('{') else json.loads(out[out.index('{'):].splitlines()[0])
        res = []
        for t in data['trees']:
            res.extend(t['nodes'])
        return res

    def texts(self):
        return self.nodes('static_text')

    def by_path(self, suffix):
        for n in self.texts():
            if n['path'].endswith(suffix):
                return n
        return None

    def bar(self):
        """Status, hint and readout, read whole from the json form."""
        ns = self.texts()
        out = {}
        for n in ns:
            p = n['path']
            if p.endswith('status_line.status'):
                out['status'] = (n['text'], n['bounds'], n['states'])
            elif p.endswith('status_bar.hint'):
                out['hint'] = (n['text'], n['bounds'], n['states'])
            elif p.endswith('sketch_status'):
                out['readout'] = (n['text'], n['bounds'], n['states'])
        return out

    def status(self):
        b = self.bar()
        return b['status'][0] if 'status' in b else ''

    def panel(self):
        """Every static text on the Properties side (x > the tree and the view)."""
        ns = self.texts()
        return [n for n in ns if 'object_list' not in n['path'] and 'status_bar' not in n['path']]

    def panel_text(self):
        return ' || '.join(n['text'] for n in self.panel())

    def buttons(self):
        return self.nodes('button')

    def rows(self):
        return [n for n in self.buttons() if 'object_list' in n['path']]

    def marks(self):
        return [n for n in self.texts() if n['path'].endswith('notice_mark')]

    def find_button(self, name, prefix=False):
        for n in self.buttons():
            if n['name'] == name or (prefix and n['name'].startswith(name)):
                return n
        raise KeyError(name)

    def press(self, name, prefix=False):
        assert name not in ['Open', 'Import STEP', 'Save As', 'Export STL', 'Export STEP', 'New', 'Recent']
        n = self.find_button(name, prefix)
        r = self.rc('ui', 'act', f'node={n["id"]}', 'press', 'wait=1')
        assert 'handled' in r, r
        return r

    def row_click(self, name, prefix=True, shift=False):
        """A real pointer click at the row's button."""
        n = self.find_button(name, prefix)
        x, y, w, h = n['bounds']
        assert w > 0, n
        cx, cy = int(x + min(w, 60) / 2), int(y + h / 2)
        extra = ['shift=1'] if shift else []
        self.rc('mouse', 'k=move', f'x={cx}', f'y={cy}', 'wait=1')
        self.rc('mouse', 'k=click', f'x={cx}', f'y={cy}', *extra, 'wait=1')

    def key(self, c, *extra):
        return self.rc('key', 'c=' + c, *extra, 'wait=1')

    def click(self, x, y, *extra):
        self.rc('mouse', 'k=move', f'x={x}', f'y={y}', 'wait=1')
        return self.rc('mouse', 'k=click', f'x={x}', f'y={y}', *extra, 'wait=1')

    def move(self, x, y):
        return self.rc('mouse', 'k=move', f'x={x}', f'y={y}', 'wait=1')

    def resize(self, w, h=820):
        return self.rc('resize', f'w={w}', f'h={h}')

    def grab(self, name):
        return self.rc('grab', 'out=' + str(self.folder / (name + '.png')))

    def quiet(self):
        """Wait until nothing on the window says it is building or checking, read twice alike."""
        last = [None]

        def ok():
            t = json.dumps([(n['path'], n.get('name'), n.get('text'), n.get('value')) for n in self.nodes()])
            if BUSY.search(t):
                last[0] = None
                return None
            if t == last[0]:
                return t
            last[0] = t
            return None
        return until(ok, 'a quiet window')

    def wait_status(self, pred, what):
        return until(lambda: (s if pred(s := self.status()) else None), what)

    def field_nodes(self):
        return self.nodes('text_field')

    def type_field(self, node_id, value, enter=True):
        n = [f for f in self.field_nodes() if f['id'] == node_id][0]
        old = n.get('value') or n.get('text') or ''
        r = self.rc('ui', 'type', f'node={node_id}', 't=' + value, 'from=0', 'to=' + str(len(old)))
        assert 'handled' in r, r
        back = [f for f in self.field_nodes() if f['id'] == node_id][0]
        got = back.get('value') or back.get('text')
        print('verified',node_id,repr(got),file=self.log,flush=True)
        assert got == value, (got, value)
        if enter:
            self.key('ReturnKey')

    def record(self, label, grab=False):
        b = self.bar()
        line = {'label': label, **{k: v for k, v in b.items()}}
        with (self.folder / 'words.jsonl').open('a') as f:
            f.write(json.dumps(line) + '\n')
        if grab:
            self.grab(label)
        print(f'[{self.name}/{label}]')
        for k in ('status', 'readout', 'hint'):
            if k in b:
                txt, bounds, st = b[k]
                print(f'   {k}: {txt!r} @ {[round(v) for v in bounds]} {st}')
        sys.stdout.flush()
        return b


@contextmanager
def window(name, part, width=None):
    path = REPORT / 'windows' / name
    path.mkdir(parents=True, exist_ok=True)
    for sub in ['data', 'locks']:
        (path / sub).mkdir(exist_ok=True)
    doc = path / 'case.solid'
    shutil.copyfile(part, doc)
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', SOLID_DATA_DIR=str(path / 'data'), SOLID_LOCK_DIR=str(path / 'locks'))
    with (path / 'app.log').open('w') as out:
        proc = sp.Popen([str(BIN / 'solid'), '--remote', str(doc)], env=env, stdout=out, stderr=sp.STDOUT, cwd=str(path))
    w = W(path, proc, name)
    try:
        until(lambda: proc.poll() is not None or f'[makepad-remote] pid={proc.pid} ' in (path / 'app.log').read_text(), 'remote ready')
        assert proc.poll() is None, (path / 'app.log').read_text()
        until(lambda: '3D view' in str(w.nodes()), '3D view')
        if width:
            w.resize(width)
        w.quiet()
        yield w
    finally:
        if proc.poll() is None:
            w.rc('quit')
        proc.wait(timeout=HANG)
        check = sp.run(['/usr/bin/pgrep', '-x', 'solid'], capture_output=True, text=True)
        gone = str(proc.pid) not in check.stdout.split()
        with (REPORT / 'closed.txt').open('a') as audit:
            print(name, proc.pid, 'exit', proc.returncode, 'gone' if gone else 'STILL THERE', file=audit)
        w.log.close()
        assert gone
