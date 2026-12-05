# Review P: review M's p5_sides.py, unchanged but for paths; run on both binaries and compared.
import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewP/probes')
from four import *
def rect_sketch(i, name, x0=30., x1=40., y0=2., y1=8.):
    pts = [dict(id=1, at=[x0, y0]), dict(id=2, at=[x1, y0]), dict(id=3, at=[x1, y1]), dict(id=4, at=[x0, y1])]
    curves = [dict(id=k+1, number=k+1, type='line', a=k+1, b=(k+1) % 4+1) for k in range(4)]
    return item(i, name, sketch=dict(plane='xy', next_ids=[5, 5, 1], points=pts, curves=curves, constraints=[], outlines=[dict(id=1, curves=[1, 2, 3, 4])]))
BASE = lambda: [box(1, 'Box 1'), item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[20.0, 20.0, 0.0]])),
                item(3, 'Fillet 2', fillet=dict(source=2, radius=3.0, edges=[[-20.0, 20.0, 0.0]])),
                box(4, 'Box 2', at=(80., 10., 0.)), rect_sketch(5, 'Sketch 1', 30., 40., 30., 40.)]
def row_xy(w, name):
    m = re.search(r'button "' + re.escape(name) + r'(?: \([^"]*\))?" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)', w.ui())
    x, y, ww, hh = map(int, m.groups()); return x + ww//2, y + hh//2
def run(tag, steps, items=None, delete='Delete', path_src=None):
    path = WORK/f'v5-{tag}.solid'
    if path_src: shutil.copy(path_src, path)
    else: write_doc(path, items or BASE(), version=41)
    before = [i['name'] for i in json.loads(path.read_text())['items']]
    with opened(path, f'v5-{tag}') as w:
        w.settled(); w.press('Iso')
        try:
            steps(w)
        except Exception as e:
            print(tag, 'STEP ERROR', repr(e)[:300])
        f = four(w, f'v5-{tag}')
        if delete == 'Delete': w.press('Delete')
        else: w.rc('key', 'c=Delete', 'shift=1', 'wait=1')
        said = w.status(); q = [b for b in w.buttons() if re.match(r'Delete (\d+|.* only)$', b)]
        if 'Cancel' in w.buttons() and q:
            qt = [t for t in w.texts('?') if '?' in t][:1]; w.press('Cancel'); said = f'QUESTION {qt} {q} (cancelled)'
        w.settled(); after = [i['name'] for i in w.save()['items']]
        gone = [n for n in before if n not in after]
        print(f'FOUR {tag}: status={f["status"]!r} lit={f["lit"]} props={f["properties"]} | {delete} -> {said!r} | gone={gone}', flush=True)
def ready_edges(w, row='Fillet 2'):
    w.pressp(row); w.exact(); w.press('Edges'); w.until('edges ready', lambda: 'Click an edge' in (w.status() or ''))
cases = sys.argv[1:]
def want(n): return not cases or n in cases
# --- tools that take a row as a pick ---
if want('revolve-sketch'): run('revolve-sketch', lambda w: (w.key('Escape'), w.press('Revolve'), w.press('Sketch 1'), print('  asks', w.status()), w.key('Escape')))
if want('revcut-sketch'): run('revcut-sketch', lambda w: (w.key('Escape'), w.press('Revolve Cut'), w.press('Sketch 1'), print('  asks', w.status()), w.key('Escape')))
if want('revolve-body'): run('revolve-body', lambda w: (w.key('Escape'), w.press('Revolve'), w.press('Box 2'), print('  body row ->', w.status(), four(w, 'v5-rb-mid'))))
if want('mirror-row'): run('mirror-row', lambda w: (w.key('Escape'), w.press('Mirror'), print('  mirror asks', w.status()), w.pressp('Fillet 2'), print('  after row', w.status()), w.key('Escape')))
if want('mirror-plane'): run('mirror-plane', lambda w: (w.pressp('Fillet 2'), w.press('Mirror'), print('  mirror asks', w.status(), [b for b in w.buttons() if 'Plane' in b or 'Front' in b][:8]), w.pressp('Box 2'), print('  after Box 2 row', w.status()), w.key('Escape')))
if want('linear-row'): run('linear-row', lambda w: (w.key('Escape'), w.press('Linear Pattern'), print('  asks', w.status()), w.pressp('Fillet 2'), print('  after row', w.status()), w.key('Escape')))
if want('fillet-row'): run('fillet-row', lambda w: (w.key('Escape'), w.press('Fillet'), print('  asks', w.status()), w.press('Box 2'), print('  after row', w.status()), w.key('Escape')))
if want('hole-row'): run('hole-row', lambda w: (w.key('Escape'), w.press('Hole'), print('  asks', w.status()), w.press('Sketch 1'), print('  after row', w.status()), w.key('Escape')))
# --- Edges ---
if want('edges-twice'): run('edges-twice', lambda w: (ready_edges(w), w.pressp('Fillet 1'), w.pressp('Fillet 1')))
if want('edges-own'): run('edges-own', lambda w: (ready_edges(w), w.pressp('Fillet 2')))
def shift_row(w, name, mod):
    x, y = row_xy(w, name); w.rc('mouse', 'k=move', f'x={x}', f'y={y}', 'wait=1'); w.rc('mouse', 'k=click', f'x={x}', f'y={y}', f'{mod}=1', 'wait=1')
if want('edges-shiftrow'): run('edges-shiftrow', lambda w: (ready_edges(w), shift_row(w, 'Box 2', 'shift')))
if want('edges-cmdrow'): run('edges-cmdrow', lambda w: (ready_edges(w), shift_row(w, 'Box 2', 'logo')))
if want('plain-shiftrow'): run('plain-shiftrow', lambda w: (w.pressp('Fillet 2'), shift_row(w, 'Box 2', 'shift')))
def view_click(w, where):
    x, y, ww, hh = w.canvas()
    if where == 'empty': w.click(x+10, y+hh-10)
    else:
        w.press('Top'); w.click(x+ww//2 + 3*ww//10, y+hh//2)  # towards +x: Box 2 at x 80
    print('  view click', where, '->', w.status())
if want('edges-viewother'): run('edges-viewother', lambda w: (ready_edges(w), view_click(w, 'other')))
if want('edges-viewempty'): run('edges-viewempty', lambda w: (ready_edges(w), view_click(w, 'empty')))
if want('plane-viewother'): run('plane-viewother', lambda w: (w.pressp('Fillet 2'), w.press('Plane'), print('  plane asks', w.status()), view_click(w, 'other')))
if want('plane-viewempty'): run('plane-viewempty', lambda w: (w.pressp('Fillet 2'), w.press('Plane'), view_click(w, 'empty')))
if want('plane-row'): run('plane-row', lambda w: (w.pressp('Fillet 2'), w.press('Plane'), w.press('Box 2'), print('  row ->', w.status())))
# --- Use Pick on a sketch on the face of Box 1 (review L's face-line.solid) with a second box ---
def faceline():
    d = json.loads((Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/review-l-probes/win/face-line.solid')).read_text())
    d['items'].append(box(3, 'Box 2', at=(80., 10., 0.))); d['next_id'] = 4
    p = WORK/'v5-faceline-src.solid'; p.write_text(json.dumps(d)); return p
def usepick(w):
    w.press('Top'); w.press('Sketch 1'); w.press('Use Pick'); print('  use pick ->', w.status())
if want('usepick-row'): run('usepick-row', lambda w: (usepick(w), w.press('Box 2'), print('  row ->', w.status())), path_src=faceline())
if want('usepick-ownrow'): run('usepick-ownrow', lambda w: (usepick(w), w.press('Sketch 1'), print('  own row ->', w.status())), path_src=faceline())
if want('usepick-viewother'): run('usepick-viewother', lambda w: (usepick(w), view_click(w, 'other')), path_src=faceline())
if want('usepick-viewempty'): run('usepick-viewempty', lambda w: (usepick(w), view_click(w, 'empty')), path_src=faceline())
if want('usepick-heading'): run('usepick-heading', lambda w: (usepick(w), w.press('Part 2'), print('  heading ->', w.status())), path_src=faceline(), delete='Shift')
if want('ctl-viewempty'): run('ctl-viewempty', lambda w: (w.press('Top'), w.press('Sketch 1'), view_click(w, 'empty')), path_src=faceline())
if want('usepick-viewempty2'): run('usepick-viewempty2', lambda w: (usepick(w), view_click(w, 'empty'), print('  buttons', [b for b in w.buttons() if 'Pick' in b or 'Cancel' in b]), w.rc('grab', f'out={WORK}/v5-usepick-empty.png')), path_src=faceline())
if want('usepick-escape'): run('usepick-escape', lambda w: (usepick(w), w.key('Escape'), print('  escape ->', w.status())), path_src=faceline())
if want('usepick-empty-shift'): run('usepick-empty-shift', lambda w: (usepick(w), view_click(w, 'empty')), path_src=faceline(), delete='Shift')
