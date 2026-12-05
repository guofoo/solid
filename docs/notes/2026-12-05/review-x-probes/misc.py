# Review X: the remaining routes on the bushing: (a) the bore face alone selected, Circular Pattern;
# (b) the back rim edge after; (c) pressed and clicked before the seed is exact; (d) Undo and Redo of a
# built pattern; (e) a round face of another part (a Cylinder part beside it, Front view).
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
d = json.loads(Path(BUSH).read_text()); d['items'] = [i for i in d['items'] if i['id'] != 8]; d['next_id'] = 8
BORE, OUTER, FLAT = (548,505), (722,580), (500,560)
def answer(w):
    w.until('an answer', lambda: (w.status() or '') and 'Building' not in w.status() and 'checking' not in w.ui()); return w.status()
def rows(w): return [b for b in w.buttons() if b.startswith('Circular Pattern ')]
def iso(w): w.expect('button "Hole 1"'); w.press('Hole 1'); w.exact(); w.press('Iso'); w.press('Fit')
def a(w):
    iso(w); w.key('Escape'); w.click(*BORE); print('   selected:', w.status())
    w.press('Circular Pattern'); print('MISC a bore alone:', answer(w), '| waiting', 'Cancel Circular Pattern' in w.ui(), '| rows', rows(w), '| vol', w.volume())
def b(w):
    iso(w); w.press('Circular Pattern'); w.expect('Cancel Circular Pattern')
    for pt in ((650, 350), (690, 395), (652, 352)):
        w.click(*pt); print('MISC b back rim', pt, answer(w)[:200], '| rows', rows(w))
        if rows(w): print('   volume', w.exact()); break
def c(w):
    w.expect('button "Hole 1"'); w.press('Hole 1'); w.press('Iso'); w.press('Fit')
    exact_then = 'checking exact' in w.ui(); w.press('Circular Pattern'); print('   pressed (seed still checking:', exact_then, ')', w.status())
    w.click(*FLAT); s1 = answer(w); print('MISC c flat before exact:', s1, '| waiting', 'Cancel Circular Pattern' in w.ui(), '| rows', rows(w))
    if 'Cancel Circular Pattern' not in w.ui(): w.press('Hole 1'); w.press('Circular Pattern')
    w.click(*BORE); answer(w); print('MISC c then bore:', w.status()[:120], '| rows', rows(w), '| vol', w.exact())
def dd(w):
    iso(w); w.press('Circular Pattern'); w.expect('Cancel Circular Pattern'); w.click(*BORE); answer(w); v = w.exact()
    w.press('Undo'); s = answer(w); print('MISC d undo:', s, '| rows', rows(w), '| waiting', 'Cancel Circular Pattern' in w.ui())
    w.press('Redo'); s = answer(w); print('MISC d redo:', s, '| rows', rows(w), '| waiting', 'Cancel Circular Pattern' in w.ui())
    w.pressp('Circular Pattern 1'); print('   volume', w.exact(), 'was', v, '| saved', w.save()['items'][-1]['pick_names'][0]['description'][:60])
def e(w):
    w.expect('button "Hole 1"'); w.press('Front'); w.press('Fit'); w.settled()
    x, y, ww, hh = w.canvas(); found = None
    w.rc('grab', f'out={OUT}/misc-e-front.png')
    if os.environ.get('E_AT'): X, Y = map(int, os.environ['E_AT'].split(',')); w.click(X, Y); found = (X, Y, w.status()); w.key('Escape')
    for xx in ([] if found else range(x+ww//2, x+ww-10, 8)):
        w.click(xx, y+hh//2); s = w.status() or ''
        if 'Cylinder' in s and 'side' in s.lower() or 'Curved' in s or ('Cylinder' in s and 'face' in s): found = (xx, y+hh//2, s); break
        w.key('Escape')
    print('   other part found', found)
    w.key('Escape'); w.press('Hole 1'); w.press('Circular Pattern'); w.expect('Cancel Circular Pattern')
    w.click(*found[:2]); print('MISC e other part round face:', answer(w), '| waiting', 'Cancel Circular Pattern' in w.ui(), '| rows', rows(w))
    w.click(*found[:2], shift=True); print('   shift-click:', answer(w), '| waiting', 'Cancel Circular Pattern' in w.ui())
CASES = dict(a=a, b=b, c=c, d=dd, e=e)
for k in sys.argv[1:] or CASES:
    doc = json.loads(json.dumps(d))
    if k == 'e':
        doc['items'].append(dict(id=8, name='Cylinder 1', position=[70.0, 0.0, 0.0], rotation=[0.0, 0.0, 0.0], color=[160,160,160], visible=True, shape=dict(type='cylinder', radius=8, height=30)))
        doc['next_id'] = 9
    p = WORK/f'misc-{k}.solid'; p.write_text(json.dumps(doc))
    try:
        with opened(p, f'misc-{k}') as w: CASES[k](w)
    except Exception as ex: traceback.print_exc(); print('MISC', k, 'ERROR', repr(ex)[:300], flush=True)
