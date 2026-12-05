# Review P: the five losses that have held a tag, on the hidden window, by the saved file.
# Run once per binary: PROBE_ROOT=<worktree> PROBE_TAG=<head|main> python3 losses.py [case ...]
import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewP/probes')
from four import *
WORK.mkdir(parents=True, exist_ok=True)
NOTES = Path('/Users/edwardtan/git/solid-new/docs/notes')

def rect_sketch(i, name, x0=30., x1=40., y0=2., y1=8.):
    pts = [dict(id=1, at=[x0, y0]), dict(id=2, at=[x1, y0]), dict(id=3, at=[x1, y1]), dict(id=4, at=[x0, y1])]
    curves = [dict(id=k+1, number=k+1, type='line', a=k+1, b=(k+1) % 4+1) for k in range(4)]
    return item(i, name, sketch=dict(plane='xy', next_ids=[5, 5, 1], points=pts, curves=curves, constraints=[], outlines=[dict(id=1, curves=[1, 2, 3, 4])]))

def run(tag, items, steps, src=None):
    path = WORK/f'{tag}.solid'
    if src: shutil.copy(src, path)
    else: write_doc(path, items, version=41)
    before = [i['name'] for i in json.loads(path.read_text())['items']]
    with opened(path, tag) as w:
        w.settled()
        try:
            steps(w)
        except Exception as e:
            print(tag, 'STEP ERROR', repr(e)[:300], flush=True)
        f = four(w, tag)
        w.press('Delete')
        said = w.status(); q = [b for b in w.buttons() if re.match(r'Delete (\d+|.* only)$', b)]
        if 'Cancel' in w.buttons() and q:
            qt = [t for t in w.texts('?') if '?' in t][:1]; w.press('Cancel'); said = f'QUESTION {qt} {q} (cancelled)'
        w.settled(); after = [i['name'] for i in w.save()['items']]
        gone = [n for n in before if n not in after]
        print(f'LOSS {tag}: status={f["status"]!r} lit={f["lit"]} props={f["properties"]} | Delete -> {said!r} | gone={gone} kept={after}', flush=True)

def plane(w):
    w.press('Top'); w.key('Escape'); w.press('Plane')
    x, y = w.centre(); w.click(x, y, shift=True)
    print('  plane after shift ->', w.status(), flush=True)
    w.key('Escape'); print('  plane after Escape ->', w.status(), flush=True)

def revcut(w):
    w.key('Escape'); w.press('Revolve Cut'); w.press('Sketch 1')
    print('  revcut asks ->', w.status(), re.findall(r'menu_item "([^"]*)"', w.ui()), flush=True)
    w.key('Escape'); print('  revcut after Escape ->', w.status(), flush=True)

def faceline():
    d = json.loads((NOTES/'2026-12-03/review-l-probes/win/face-line.solid').read_text())
    d['items'].append(box(3, 'Box 2', at=(80., 10., 0.))); d['next_id'] = 4
    p = WORK/'faceline-src.solid'; p.write_text(json.dumps(d)); return p

def usepick(w):
    w.press('Top'); w.press('Sketch 1'); w.press('Use Pick'); print('  use pick ->', w.status(), flush=True)
    x, y, ww, hh = w.canvas(); w.click(x+10, y+hh-10); print('  empty click ->', w.status(), flush=True)

def edges_row(w):
    w.press('Iso'); w.pressp('Fillet 2'); w.exact()
    w.press('Edges'); w.until('edges ready', lambda: 'Click an edge' in (w.status() or ''))
    w.pressp('Fillet 1'); print('  row pressed ->', w.status(), '| Edges open:', 'Cancel Edges' in w.buttons(), flush=True)

def face_fillet(w):
    w.press('Top'); w.key('Escape')
    x, y = w.centre(); w.click(x, y); print('  face clicked ->', w.status(), flush=True)
    w.press('Fillet'); print('  Fillet ->', w.status(), flush=True)
    w.key('Escape'); print('  Escape ->', w.status(), flush=True)

FIL = lambda: [box(1, 'Box 1'), item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[20.0, 20.0, 0.0]])),
               item(3, 'Fillet 2', fillet=dict(source=2, radius=3.0, edges=[[-20.0, 20.0, 0.0]]))]
CASES = {
    'plane-shift-escape': lambda: run('plane-shift-escape', [box(1, 'Box 1')], plane),
    'revcut-escape': lambda: run('revcut-escape', [box(1, 'Box 1'), rect_sketch(2, 'Sketch 1')], revcut),
    'usepick-empty': lambda: run('usepick-empty', None, usepick, src=faceline()),
    'edges-row': lambda: run('edges-row', FIL(), edges_row),
    'face-fillet-escape': lambda: run('face-fillet-escape', [box(1, 'Box 1')], face_fillet),
}
for name in sys.argv[1:] or list(CASES):
    CASES[name]()
