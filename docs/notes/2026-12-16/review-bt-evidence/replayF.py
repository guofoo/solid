"""Law F replay: the measurement's Sketch on Face cases (faces.tsv), each on a hidden window of a copy,
by its route (S: the pick then the press; T: the tool then the pick). Bar read whole (json=1).
Expected words written here by hand from the ruling's sentences (not taken from the program)."""
import subprocess as sp, os, shutil, sys, json, csv, ast
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import r

HERE = Path(__file__).parent
EVID = Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/finishsay1-stage1-evidence')
P = 'Click a flat face or a plane to start a sketch on it.'
LINE = 'Line: click the corners. Return closes the outline'
FIXED = 'Sketch fixed where the face is now'
EXPECT = {
    'flat': LINE, 'rollback': LINE, 'plane': LINE, 'hidden plane': LINE, 'top cylinder': LINE,
    'nested face': LINE, 'imported': LINE, 'approximate': FIXED,
    'cone': 'The wall of Cone 1 is curved. ' + P,
    'import curve': 'The imported face 1 of replay-cone is curved. ' + P,
    'cylinder': 'The wall of Cylinder 1 is curved. ' + P,
    'sphere': 'The wall of Sphere 1 is curved. ' + P,
    'fillet': 'The blend of Fillet 1 is curved. ' + P,
    'hole wall': 'The wall of Hole 1, copy 2 of Linear Pattern 1 is curved. ' + P,
    'triangle-round': 'That face on Fillet 1 is curved. ' + P,
    'hidden': {'T': 'No face here. ' + P, 'S': P},
    'nothing': {'T': 'No face here. ' + P, 'S': P},
    'hidden row': 'Part 1 is hidden. Show Part 1, then click a flat face.',
    'past rollback': 'Fillet 1 is rolled back. Roll forward, then click a flat face.',
    'edge': 'You picked Box 1 edge (front / top). Click inside a flat face.',
    'vertex': 'You picked Box 1 edge (front / top). Click inside a flat face.',
    'edge of blend': 'You picked edge at Extrude 1 top / Fillet 1 blend. Click inside a flat face.',
    'sketch': {'S': 'Sketch 6 is a sketch. ' + P, 'T': 'Selected Sketch 6. Sketch on Face cancelled'},
    'failed sketch row': {'S': 'Sketch 3 is a sketch. ' + P, 'T': 'Selected Sketch 3. Sketch on Face cancelled'},
    'heading': 'Part 1 is a heading. ' + P,
    'body': 'You clicked the Box 1 row. ' + P,
    'failed': 'You clicked the Fillet 2 row. ' + P,
    'unresolved plane': 'Wait for the plane, or repair its face with Use Pick',
    'absent solid': 'The selected body could not be built: Cannot build this sketch because two outlines overlap.',
}


def open_window(name, part):
    folder = HERE / 'replayF' / name
    if folder.exists():
        shutil.rmtree(folder)
    (folder / 'data').mkdir(parents=True)
    (folder / 'locks').mkdir()
    doc = folder / 'case.solid'
    shutil.copyfile(part, doc)
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', SOLID_DATA_DIR=str(folder / 'data'), SOLID_LOCK_DIR=str(folder / 'locks'))
    log = (folder / 'app.log').open('w')
    proc = sp.Popen([str(r.BIN / 'solid'), '--remote', str(doc)], env=env, stdout=log, stderr=sp.STDOUT, cwd=str(folder))
    w = r.W(proc.pid)
    r.until(lambda: proc.poll() is not None or f'pid={proc.pid} ' in (folder / 'app.log').read_text(), 'remote ready')
    r.until(lambda: '3D view' in str(w.nodes()), '3D view')
    w.quiet()
    return proc, w, doc


def close(proc, w, name):
    if proc.poll() is None:
        w.rc('quit')
    proc.wait(timeout=r.HANG)
    gone = str(proc.pid) not in sp.run(['/usr/bin/pgrep', '-x', 'solid'], capture_output=True, text=True).stdout.split()
    with (HERE / 'windows.txt').open('a') as f:
        print(proc.pid, name, 'quit, exit', proc.returncode, 'gone' if gone else 'STILL THERE', file=f)


def sof_open(w):
    try:
        return w.find_button('Sketch on Face').get('states')
    except KeyError:
        return 'not on the toolbar'


def pick(w, click):
    if click.startswith('['):
        x, y = ast.literal_eval(click)
        w.click(x, y)
    else:
        w.row_click(click, prefix=True)
    w.quiet()


def main(only=None):
    rows = list(csv.DictReader(open(EVID / 'faces.tsv'), delimiter='\t'))
    results = []
    for row in rows:
        name, fixture, view, target, route, click = (row[k] for k in ('window', 'fixture', 'view', 'target', 'route', 'click'))
        if target == 'rebuild' or (only and name not in only):
            continue
        want = EXPECT[target]
        if isinstance(want, dict):
            want = want[route]
        part = EVID / 'parts' / f'{fixture}.solid.unchecked'
        proc, w, doc = open_window(name, part)
        before = doc.read_bytes()
        try:
            w.press(view); w.quiet()
            if target in ('rollback', 'past rollback'):
                w.row_click('Fillet 1', prefix=True); w.quiet(); w.press('Roll Back'); w.quiet(); w.key('Escape'); w.quiet()
            first = None
            if route == 'S':
                pick(w, click)
                first = w.status()
                w.press('Sketch on Face'); w.quiet()
            else:
                w.press('Sketch on Face'); w.quiet()
                pick(w, click)
            bar = w.status()
            states = sof_open(w)
            editor = any(n.get('name') == 'Finish Sketch' for n in w.buttons())
            ok = bar == want or bar.startswith(want.rstrip('.') + '. ') or (want == FIXED and bar.startswith(FIXED))
            # after a refusal, the tool should be in hand: a flat-face click must then open a sketch
            results.append((name, target, route, ok, first, bar, states, editor))
            print(('ok ' if ok else 'BAD'), name, target, route, '| first:', first, '| bar:', bar, '| tool:', states, '| editor:', editor, flush=True)
        except Exception as e:
            results.append((name, target, route, False, None, 'ERROR ' + str(e)[:200], None, None))
            print('ERR', name, e, flush=True)
        finally:
            close(proc, w, name)
            if doc.read_bytes() != before:
                print('   note: the copy changed on disk', name, flush=True)
    bad = [x for x in results if not x[3]]
    print(f'replayF: {len(results)} cases, {len(results) - len(bad)} as ruled, {len(bad)} not')


if __name__ == '__main__':
    main(set(sys.argv[1:]) or None)
