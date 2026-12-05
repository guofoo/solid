import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from four import *
def rect_sketch(i, name, x0, x1, y0, y1):
    pts = [dict(id=1, at=[x0, y0]), dict(id=2, at=[x1, y0]), dict(id=3, at=[x1, y1]), dict(id=4, at=[x0, y1])]
    curves = [dict(id=k+1, number=k+1, type='line', a=k+1, b=(k+1) % 4+1) for k in range(4)]
    return item(i, name, sketch=dict(plane='xy', next_ids=[5, 5, 1], points=pts, curves=curves, constraints=[], outlines=[dict(id=1, curves=[1, 2, 3, 4])]))
def doc(extra=()):
    items = [rect_sketch(1, 'Sketch 1', 30., 40., 30., 40.), item(2, 'Extrude 1', extrude=dict(sketch=1, height=10.0, both=False, draft=0.0)),
             box(3, 'Wall', w=40., h=40., d=4., at=(35., 35., 40.)),
             box(4, 'Block', w=20., h=20., d=20., at=(-40., 10., 0.)), item(5, 'Fillet 1', fillet=dict(source=4, radius=2.0, edges=[[-30.0, 20.0, 0.0]]))]
    return items + list(extra)
def props_all(w):
    return re.findall(r'text_field ="([^"]*)" focusable,editable 1154,(\d+) ', w.ui())[:3]
def click_at(w, fx, fy):
    x, y, ww, hh = w.canvas(); w.click(int(x + ww*fx), int(y + hh*fy)); print('  click ->', w.status())
def run(tag, steps, delete='Delete'):
    path = WORK/f'p6-{tag}.solid'; write_doc(path, doc(), version=41)
    before = [i['name'] for i in json.loads(path.read_text())['items']]
    with opened(path, f'p6-{tag}') as w:
        w.settled(); w.press('Front'); w.press('Fit')
        steps(w)
        f = four(w, f'p6-{tag}'); pa = props_all(w)
        if delete == 'Delete': w.press('Delete')
        elif delete == 'Shift': w.rc('key', 'c=Delete', 'shift=1', 'wait=1')
        else: delete(w)
        said = w.status(); q = [b for b in w.buttons() if re.match(r'Delete (\d+|.* only)$', b)]
        if 'Cancel' in w.buttons() and q:
            qt = [t for t in w.texts('?') if '?' in t][:1]; w.press('Cancel'); said = f'QUESTION {qt} {q} (cancelled)'
        w.settled(); after = json.loads(json.dumps(w.save()))
        names = [i['name'] for i in after['items']]
        gone = [n for n in before if n not in names]
        print(f'NAMED {tag}: status={f["status"]!r} lit={f["lit"]} props={pa} | {delete if isinstance(delete, str) else "custom"} -> {said!r} | gone={gone}', flush=True)
        return after
O = sys.argv[1:]
def go(n): return not O or n in O
# the frame: Front view after Fit; find where things are by a picture first
if go('look'):
    path = WORK/'p6-look.solid'; write_doc(path, doc(), version=41)
    with opened(path, 'p6-look') as w:
        w.settled(); w.press('Front'); w.press('Fit'); w.rc('grab', f'out={WORK}/p6-look.png'); print('canvas', w.canvas())
WALL = (0.674, 0.447); BLOCK = (0.27, 0.62)
def edit_first_number(w):
    fl = re.findall(r'#([a-f0-9]+) text_field ="([^"]*)" focusable,editable 1154,(\d+) ', w.ui())
    print('  fields', [(v, y) for _, v, y in fl][:6])
    node, val, _ = next((n, v, y) for n, v, y in fl if re.fullmatch(r'-?\d+(\.\d+)?', v))
    w.rc('ui', 'type', f'node={node}', 't=12', 'from=0', f'to={len(val)}'); w.key('ReturnKey'); w.settled()
    print('  edited', val, '-> 12:', w.status())
if go('n1'): run('n1-extrude-wall-delete', lambda w: (w.press('Extrude 1'), click_at(w, *WALL)))
if go('n2'): run('n2-extrude-wall-shift', lambda w: (w.press('Extrude 1'), click_at(w, *WALL)), delete='Shift')
if go('n3'): run('n3-fillet-wall-delete', lambda w: (w.pressp('Fillet 1'), click_at(w, *WALL)))
if go('n5'): run('n5-extrude-block-delete', lambda w: (w.press('Extrude 1'), click_at(w, *BLOCK)))
if go('n6'): run('n6-nothing-wall-delete', lambda w: (click_at(w, *WALL)))
if go('n4'):
    d = run('n4-extrude-wall-edit', lambda w: (w.press('Extrude 1'), click_at(w, *WALL), edit_first_number(w)), delete=lambda w: None)
    print('  N4 saved', [(i['name'], i.get('extrude'), i.get('shape')) for i in d['items'] if i['name'] in ('Extrude 1', 'Wall')])
if go('n7'):
    d = run('n7-fillet-wall-edit', lambda w: (w.pressp('Fillet 1'), click_at(w, *WALL), edit_first_number(w)), delete=lambda w: None)
    print('  N7 saved', [(i['name'], i.get('fillet'), i.get('shape')) for i in d['items'] if i['name'] in ('Fillet 1', 'Wall')])
