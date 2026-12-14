"""A2 (b): open each part on a hidden window of the frozen v0.34.3 build and of the head; record,
at open, every row's label and the bar; then the root's final answer; then, with no gesture made on
any sketch, each sketch row selected (the panel's words) and Edit Sketch entered and left with
nothing done (the bar). Waits are for what can be observed, up to tools/gate/hang-seconds."""
import json, os, re, shutil, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
W = Path('/Users/edwardtan/git/solid-new/.worktrees/new/reviewP')
TOPS = {'old': Path('/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3'), 'new': W / 'target/release'}
HANG = int(os.environ.get('HANG') or (W / 'tools/gate/hang-seconds').read_text())
BUSY = ('Solving sketch', 'checking exact geometry', 'Building', 'building', 'Updating', 'Rechecking', 'Inspecting sketch')
FORBIDDEN = ('Open', 'Import STEP', 'Save', 'Save As', 'Export STL', 'Export STEP')


class Window:
    def __init__(self, side, label, src):
        self.top = TOPS[side]
        self.dir = HERE / 'windows' / f'{side}-{label}'
        if self.dir.exists():
            shutil.rmtree(self.dir)
        self.dir.mkdir(parents=True)
        self.path = self.dir / (label + '.solid')
        shutil.copyfile(src, self.path)

    def rc(self, *args):
        return subprocess.run([self.top / 'solid-remote', str(self.p.pid), *args], capture_output=True, text=True, timeout=HANG).stdout

    def ui(self):
        return self.rc('ui')

    def wait(self, test, what):
        end = time.monotonic() + HANG
        tree = ''
        while time.monotonic() < end:
            assert self.p.poll() is None, 'window stopped'
            tree = self.ui()
            if test(tree):
                return tree
        (self.dir / 'timeout.txt').write_text(tree)
        raise AssertionError(f'waited {HANG} s for {what}')

    def press(self, name):
        assert name not in FORBIDDEN, name
        answer = self.rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
        assert 'handled:' in answer, (name, answer[:200])

    def __enter__(self):
        data, locks = self.dir / 'data', self.dir / 'locks'
        data.mkdir(); locks.mkdir()
        env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1500x980@1', SOLID_DATA_DIR=str(data), SOLID_LOCK_DIR=str(locks))
        with open(self.dir / 'app.log', 'w') as sink:
            self.p = subprocess.Popen([self.top / 'solid', '--remote', self.path], env=env, stdout=sink, stderr=sink)
        end = time.monotonic() + HANG
        while 'pid=' not in (self.dir / 'app.log').read_text():
            assert time.monotonic() < end and self.p.poll() is None, 'no remote pid'
            time.sleep(0.1)
        return self

    def __exit__(self, *args):
        if self.p.poll() is None:
            self.rc('quit')
            self.p.wait(timeout=HANG)
        check = subprocess.run(['pgrep', '-f', str(self.path)], capture_output=True, text=True)
        assert str(self.p.pid) not in check.stdout.split(), 'still running'
        self.exit = self.p.returncode


def bar(t):
    return next((l.split('"')[1] for l in t.splitlines() if 'static_text "' in l and ' 11,949 ' in l), '')


def rows(t):
    out, inside = [], False
    for l in t.splitlines():
        if re.match(r'\s+#\w+ list ', l):
            inside = True
            continue
        if inside:
            if not l.startswith('    '):
                break
            m = re.match(r'\s+#\w+ button "([^"]*)"', l)
            if m:
                out.append(m[1])
    return out


def panel(t):
    return [l.split('"')[1] for l in t.splitlines() if 'static_text "' in l and re.search(r' 1263,\d+ ', l)]


def settled(t):
    return '3D view' in t and bar(t) and not any(b in t for b in BUSY) and (rows(t) or 'Nothing selected' in t)


def run(side, label, src):
    rec = {'side': side, 'label': label}
    with Window(side, label, src) as v:
        t = v.wait(settled, 'the document open and its rows')
        rec['open_rows'], rec['open_bar'] = rows(t), bar(t)
        roots = [r for r in rec['open_rows']]
        # The root body's final answer (its rows are final once it is).
        body = next((r for r in rows(t) if not r.startswith('Part ') and not r.startswith('Sketch') and not r.startswith('Plane')), None)
        if body:
            v.press(body)
            final = lambda t: settled(t) and (any('mm3' in p or 'unavailable' in p for p in panel(t))
                                              or any(r.startswith(body.split(' (')[0]) and '(failed)' in r for r in rows(t)))
            t = v.wait(final, 'the final answer of ' + body)
            rec['root'] = body
            rec['root_bar'], rec['root_panel'] = bar(t), [p for p in panel(t) if 'mm' in p or 'fail' in p.lower() or 'approx' in p.lower() or 'exact' in p.lower()]
        rec['rows'] = rows(t)
        rec['sketches'] = {}
        for name in [r for r in rec['rows'] if r.startswith('Sketch ')]:
            s = {}
            if name not in rows(v.ui()):
                rec['sketches'][name] = {'gone': True}
                continue
            v.press(name)
            t = v.wait(lambda t: settled(t) and (bar(t).startswith('Selected') or 'failed' in bar(t)), 'selection of ' + name)
            s['select_bar'], s['panel'] = bar(t), panel(t)
            v.press('Edit Sketch')
            t = v.wait(lambda t: 'button "Finish Sketch"' in t and not any(b in t for b in BUSY), 'the editor of ' + name)
            s['edit_bar'] = bar(t)
            v.press('Finish Sketch')
            t = v.wait(lambda t: 'button "Finish Sketch"' not in t and '3D view' in t and bar(t) and not any(b in t for b in BUSY), 'Finish Sketch of ' + name)
            s['finish_bar'], s['finish_rows'] = bar(t), rows(t)
            rec['sketches'][name] = s
        rec['changed_on_disk'] = v.path.read_bytes() != Path(src).read_bytes()
    rec['exit'] = v.exit
    return rec


if __name__ == '__main__':
    parts = json.loads((HERE / 'parts.json').read_text())
    out = HERE / 'results.jsonl'
    done = set()
    if out.exists():
        done = {(r['side'], r['label']) for r in map(json.loads, out.read_text().splitlines())}
    budget = float(sys.argv[1]) if len(sys.argv) > 1 else 480.
    start = time.monotonic()
    for label, src in parts:
        for side in ('old', 'new'):
            if (side, label) in done:
                continue
            if time.monotonic() - start > budget:
                print('budget spent; run again', flush=True)
                sys.exit(3)
            try:
                rec = run(side, label, src)
            except AssertionError as e:
                rec = {'side': side, 'label': label, 'error': str(e)}
            with open(out, 'a') as f:
                f.write(json.dumps(rec) + '\n')
            print(side, label, rec.get('open_bar', rec.get('error')), flush=True)
    print('all done', flush=True)
