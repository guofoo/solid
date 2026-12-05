# Review Q part 1: the losses that have held a tag, on the hidden window, each to the saved file.
from lib import *

TWO = lambda: [box(1, 'Box 1'), box(2, 'Box 2', at=(60., 10., 0.))]

def base(tag, items):
    p = fixture(tag, items); before = [i['name'] for i in items]; return p, before

def plane_shift_escape():
    t = 'p1-plane'; p, before = base(t, [box(1, 'Box 1')])
    with opened(p, t) as w:
        w.settled(); w.press('Top'); w.key('Escape'); w.press('Plane')
        x, y = w.centre(); w.click(x, y, shift=True); print(' plane shift ->', w.status())
        w.key('Escape'); print(' escape ->', w.status())
        receipt(w, t, before)

def revcut(inside_sketch=False, n=''):
    t = 'p1-revcut' + ('-insketch' if inside_sketch else '') + str(n); p, before = base(t, [box(1, 'Box 1'), rect_sketch(2, 'Sketch 1')])
    with opened(p, t) as w:
        w.settled(); w.key('Escape')
        if inside_sketch:
            row(w, 'Sketch 1'); w.press('Edit Sketch') if 'Edit Sketch' in w.buttons() else dbl(w, 'Sketch 1')
            print(' in sketch ->', w.status(), [b for b in w.buttons() if 'Sketch' in b][:6])
        w.press('Revolve Cut')
        if not inside_sketch: w.press('Sketch 1')
        print(' asks ->', w.status(), menus(w))
        w.key('Escape'); print(' escape ->', w.status(), '| sketch open:', 'Close Sketch' in w.buttons() or 'Exit Sketch' in w.buttons(), [b for b in w.buttons() if 'Sketch' in b][:6])
        if inside_sketch:
            print(' delete inside the sketch:'); receipt(w, t+'-in', before)
            print(' after delete, buttons:', [b for b in w.buttons() if 'Sketch' in b][:4])
        receipt(w, t, before)

def faceline(second=True):
    d = json.loads(Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/review-l-probes/win/face-line.solid').read_text())
    if second: d['items'].append(box(3, 'Box 2', at=(80., 10., 0.))); d['next_id'] = 4
    p = WORK/'faceline-src.solid'; p.write_text(json.dumps(d)); return p, [i['name'] for i in d['items']]

def usepick(order):
    t = 'p1-usepick-' + order; src, before = faceline(order == 'new'); p = copyof(t, src)
    with opened(p, t) as w:
        w.settled(); w.press('Top'); w.press('Sketch 1')
        if order == 'new':
            w.press('Use Pick'); print(' use pick ->', w.status())
            empty(w); print(' empty ->', w.status())
        else:  # v0.34's order: the face first, then Use Pick
            x, y = w.centre(); w.click(x, y); print(' face clicked ->', w.status())
            w.press('Use Pick'); print(' use pick ->', w.status())
            empty(w); print(' empty ->', w.status())
        receipt(w, t, before)

FIL = lambda: [box(1, 'Box 1'), item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[20.0, 20.0, 0.0]])),
               item(3, 'Fillet 2', fillet=dict(source=2, radius=3.0, edges=[[-20.0, 20.0, 0.0]]))]

def edges_row():
    t = 'p1-edges-row'; p, before = base(t, FIL())
    with opened(p, t) as w:
        w.settled(); w.press('Iso'); w.pressp('Fillet 2'); w.exact()
        w.press('Edges'); w.until('edges ready', lambda: 'Click an edge' in (w.status() or ''))
        w.pressp('Fillet 1'); print(' row pressed ->', w.status(), '| Edges open:', 'Cancel Edges' in w.buttons())
        receipt(w, t, before)

def select_recent(w, path):
    if not any(path.name in m for m in re.findall(r'(?:button|menu_item) "([^"]*)"', w.ui())): w.press('Recent')
    m = w.until('recent '+path.name, lambda: re.search(r'#([0-9a-f]+) (?:button|menu_item) "[^"]*'+re.escape(path.name)+r'[^"]*"', w.ui()))
    w.rc('ui', 'act', f'node={m[1]}', 'press', 'wait=1')

def recent(tool):
    t = 'p1-recent-'+tool.replace(' ', ''); b = fixture(t+'-b', [box(1, 'Recent body'), box(2, 'Second', at=(60., 10., 0.))])
    a = fixture(t, TWO())
    with opened(b, t+'-teach', data=t) as w: w.settled()
    with opened(a, t, data=t) as w:
        w.settled(); w.press(tool)
        if tool != 'Plane': row(w, 'Box 1')
        print(' tool waits ->', w.status())
        select_recent(w, b); w.until('opened', lambda: b.name in w.title()); w.settled()
        w.path = b
        receipt(w, t, ['Recent body', 'Second'])

def n7():
    t = 'p1-n7'; p, before = base(t, [box(1, 'First'), box(2, 'Second', at=(60., 10., 0.)), box(3, 'Third', at=(120., 10., 0.))])
    with opened(p, t) as w:
        w.settled(); w.key('Escape'); w.press('Linear Pattern'); row(w, 'First'); print(' picked ->', w.status())
        ms = rcrow(w, 'Second'); print(' menu ->', ms)
        w.menu('Delete'); said = w.status(); q = question(w); print(' menu Delete ->', said, q, qtext(w))
        f = four(w, t); print(' four after ->', f)
        if q: w.press('Cancel')
        print('CASE', t, 'gone=', [n for n in before if n not in names_saved(w)])

def sketch_delete():
    t = 'p1-sketch-delete'; p, before = base(t, [box(1, 'Box 1'), rect_sketch(2, 'Sketch 1')])
    with opened(p, t) as w:
        w.settled(); w.key('Escape'); row(w, 'Sketch 1'); w.press('Edit Sketch'); print(' in sketch ->', w.status())
        receipt(w, t, before)

if __name__ == '__main__':
    for f, a in [(plane_shift_escape, ()), (revcut, ()), (revcut, (True,)), (usepick, ('new',)), (usepick, ('old',)),
                 (edges_row, ()), (recent, ('Plane',)), (recent, ('Linear Pattern',)), (n7, ()), (sketch_delete, ())]:
        if len(sys.argv) > 1 and f.__name__ not in sys.argv[1:]: continue
        print('==', f.__name__, a, flush=True); wrap(f, *a)
