# Review Q helpers on top of review P's mw.py/four.py (copied here, paths changed).
import sys, json, re, shutil, traceback
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/probes')
from four import *
from math import tan, radians, sin, atan, hypot

def fixture(tag, items):
    p = WORK/(tag+'.solid'); write_doc(p, items, version=41); return p

def copyof(tag, src):
    p = WORK/(tag+'.solid'); shutil.copy(src, p); return p

def rect_sketch(i, name, x0=30., x1=40., y0=2., y1=8., plane='xy'):
    pts = [dict(id=1, at=[x0, y0]), dict(id=2, at=[x1, y0]), dict(id=3, at=[x1, y1]), dict(id=4, at=[x0, y1])]
    curves = [dict(id=k+1, number=k+1, type='line', a=k+1, b=(k+1) % 4+1) for k in range(4)]
    return item(i, name, sketch=dict(plane=plane, next_ids=[5, 5, 1], points=pts, curves=curves, constraints=[], outlines=[dict(id=1, curves=[1, 2, 3, 4])]))

def row(w, n):
    return w.pressp(n)

def rr(w, name, shift=False):
    m = re.search(r'button "'+re.escape(name)+r'(?: \([^"]*\))?" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)', w.ui())
    if not m: raise KeyError(name)
    x, y, ww, hh = map(int, m.groups()); w.click(x+ww//2, y+hh//2, shift)

def dbl(w, name):
    m = re.search(r'button "'+re.escape(name)+r'(?: \([^"]*\))?" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)', w.ui())
    x, y, ww, hh = map(int, m.groups()); X, Y = x+ww//2, y+hh//2
    w.rc('mouse', 'k=move', f'x={X}', f'y={Y}', 'wait=1')
    return w.rc('mouse', 'k=dblclick', f'x={X}', f'y={Y}', 'wait=1')

def point(w, u, vv, sz=None):
    x, y, ww, hh = w.canvas(); a = radians(16)
    scale = hh/200 if not sz else hh*sin(min(atan(tan(a)*ww/hh), a))/(1.08*tan(a)*hypot(*sz))
    return round(x+ww/2+u*scale), round(y+hh/2-vv*scale)

def click_at(w, u, vv, sz=None, shift=False):
    X, Y = point(w, u, vv, sz); w.click(X, Y, shift)

def empty(w):
    x, y, ww, hh = w.canvas(); w.click(x+15, y+hh-15)

def menus(w): return re.findall(r'menu_item "([^"]+)"', w.ui())

def rcrow(w, label):
    t = w.ui(); m = re.search(r'button "'+re.escape(label)+r'(?: \([^"]*\))?" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)', t); assert m, label
    x, y, ww, hh = map(int, m.groups()); yy = y+hh//2
    for b in (1, 2):
        for xx in (x+ww//2, x-6, 45, 34, 10, x+ww+1):
            w.rc('mouse', 'k=move', f'x={xx}', f'y={yy}', 'wait=1')
            w.rc('click', f'x={xx}', f'y={yy}', f'b={b}', 'wait=1')
            ms = menus(w)
            if ms: return ms
    return []

def rcview(w, X, Y):
    w.rc('mouse', 'k=move', f'x={X}', f'y={Y}', 'wait=1')
    w.rc('mouse', 'k=click', f'x={X}', f'y={Y}', 'b=1', 'wait=1')
    return menus(w)

def show(w, name):
    w.pressp(name)
    def done():
        t = w.ui()
        if any(x in t for x in ('checking exact geometry', '(checking)', 'rechecking', 'updating...')): return None
        m = re.search(r'(?P<approx>about )?[^"\n]*?, (?:volume |about )(?P<v>[0-9.]+) mm3', t)
        if m: return m['v']
        if any(name+' (failed)' == b for b in w.buttons()): return 'failed'
        return None
    return w.until('show '+name, done)

def question(w):
    bs = [b for b in w.buttons() if re.match(r'Delete (\d+|.* only|.*)$', b) and b not in ('Delete',)]
    return bs if 'Cancel' in w.buttons() and bs else []

def qtext(w):
    return [t for t in w.texts('?', 'goes with', 'and what is built', 'Nothing is deleted') ][:3]

def names_saved(w):
    return [i['name'] for i in w.save()['items']]

def do_delete(w, how='key', answer='cancel'):
    """Press Delete by a route; return (status, question buttons, question words), then answer."""
    if how == 'key': w.rc('key', 'c=Delete', 'wait=1')
    elif how == 'shift': w.rc('key', 'c=Delete', 'shift=1', 'wait=1')
    elif how == 'button': w.press('Delete')
    said = w.status(); q = question(w); qt = qtext(w) if q else []
    if q:
        if answer == 'cancel': w.press('Cancel')
        elif answer == 'yes':
            b = [x for x in q if not x.endswith(' only')][0]; w.press(b)
    return said, q, qt

def receipt(w, tag, before, how='key', answer='cancel'):
    f = four(w, tag)
    said, q, qt = do_delete(w, how, answer)
    w.settled(); after = names_saved(w)
    gone = [n for n in before if n not in after]
    line = f'{tag}: status={f["status"]!r} lit={f["lit"]} props={f["properties"]} | {how} -> {said!r} Q={q} {qt} | gone={gone}'
    print('CASE', line, flush=True)
    return dict(four=f, said=said, q=q, gone=gone, after=after)

def wrap(f, *a):
    try: return f(*a)
    except Exception: traceback.print_exc(); print('PROBE ERROR', f.__name__, a, flush=True)
