# Review Q part 3: Up to Face as a field's own pick: every exit; a round face, a face of another part,
# a face of the row itself; Undo after; save and reopen.
from special import *

def sk(i, name, x0, x1, z0, z1):
    return rect_sketch(i, name, x0, x1, z0, z1, plane='xz')

def UFX():
    s = sk(3, 'Sketch 1', -4., 4., -4., 4.); s['position'] = [0., 20., 0.]
    return [box(1, 'Stock', 40, 20, 30, (0., 10., 0.)), box(2, 'Wall', 40, 40, 4, (0., 20., -30.)), s]

def end_field(w):
    for i, (n, v) in enumerate(fields(w.ui())):
        if v in ('Blind', 'Up to Face', 'Through All', 'Mid Plane') or 'Blind' in v: return i
    return None

def open_upto(w):
    row(w, 'Union 1'); i = end_field(w)
    print('   fields of Union 1:', [v for _, v in fields(w.ui())][:8], 'end index', i, flush=True)
    field(w, i, 'Up to Face'); print('   Up to Face chosen ->', w.status(), '|', state(w, 'uf-open'), flush=True)
    return i

def case(exit):
    t = 'uf-'+exit; p = fixture(t, UFX()); before = [i['name'] for i in UFX()]
    with opened(p, t) as w:
        w.settled(); w.key('Escape'); row(w, 'Sketch 1'); rr(w, 'Stock', shift=True); w.press('Extrude')
        w.until('Union 1', lambda: 'Union 1' in ' '.join(w.buttons())); show(w, 'Union 1')
        w.key('Escape'); w.press('Top'); w.press('Fit'); x, y = w.centre()
        found = {}
        for dx, dy in ((0, 0), (-60, 0), (60, 0), (0, -120), (0, 120), (0, -160), (0, 160), (0, -200), (0, 200)):
            w.click(x+dx, y+dy); st = w.status() or ''
            for k in ('Stock', 'Wall', 'Union 1', 'Extrude'):
                if k in st and 'top' in st and k not in found: found[k] = (x+dx, y+dy, st)
        print(' ', t, 'clicks:', found, flush=True); w.key('Escape')
        stock = found.get('Stock', found.get('Union 1'))[:2]; wall = found.get('Wall', (x, y-160, ''))[:2]
        open_upto(w)
        if exit == 'escape': w.key('Escape')
        elif exit == 'command': w.press('Sphere')
        elif exit == 'row': row(w, 'Stock')
        elif exit == 'empty': empty(w)
        elif exit == 'undo': w.press('Undo')
        elif exit == 'wallface': w.click(*wall)
        elif exit == 'ownface': w.click(x, y)
        elif exit == 'stockface': w.click(*stock)
        elif exit == 'wallface-undo': w.click(*wall); w.settled(); print('   picked ->', w.status()); w.press('Undo')
        w.settled(); print('   after', exit, ':', state(w, t+'-a'), flush=True)
        said, q, qt = do_delete(w, 'key', 'cancel'); after = names_saved(w)
        print(f'CASE uf-{exit}: Delete -> {said!r} {q} gone={[n for n in before if n not in after]}', flush=True)
        d = json.loads(p.read_text()); print('   saved Union 1:', [{k: v for k, v in i.items() if k in ('extrude', 'combine', 'pick_names')} for i in d['items'] if i['name'] in ('Union 1',)], flush=True)
    if exit in ('wallface', 'wallface-undo', 'ownface', 'stockface'):
        with opened(p, t+'-reopen') as w:
            w.settled(); v = show(w, 'Union 1'); print('   reopened:', w.status(), 'volume', v, [vv for _, vv in fields(w.ui())][:6], flush=True)

if __name__ == '__main__':
    for e in (sys.argv[1:] or ['escape', 'command', 'row', 'empty', 'undo', 'wallface', 'ownface', 'stockface', 'wallface-undo']):
        wrap(case, e)
