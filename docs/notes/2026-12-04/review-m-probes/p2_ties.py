import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
# The sketch's ties and the notice: a point clicked on the box's edge (projected into a sketch on its top),
# then the box made deeper (30 -> 40): is the point still tied, does it follow, and what does the notice say?
path = WORK/'ties.solid'; shutil.copy(ROOT/'docs/notes/2026-12-03/review-l-probes/win/face-line.solid', path)
def sk(w): return json.loads(path.read_text())['items'][0]['sketch']
def fields(w): return re.findall(r'text_field(?: ="([^"]*)")?', w.ui())
def enter(w, idx, text):
    node = w.rc('ui', 'find', 'role=text_field', f'nth={idx}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    w.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}'); w.key('ReturnKey')
with opened(path, 'ties') as w:
    w.settled(); w.press('Sketch 1'); w.press('Edit Sketch'); w.press('Point')
    cx, cy = w.centre(); cal = []
    for dx, dy in [(-120, -80), (120, 80), (120, -80)]:
        x, y = cx+dx, cy+dy; w.rc('mouse', 'k=click', f'x={x}', f'y={y}', 'alt=1', 'wait=1')
        w.save(); p = sk(w)['points'][-1]['at']; cal.append((x, y, p[0], p[1])); w.press('Undo'); w.press('Point')
    (x0, y0, u0, v0), (x1, y1, u1, v1), (x2, y2, u2, v2) = cal
    det = (x1-x0)*(y2-y0)-(x2-x0)*(y1-y0)
    a = ((u1-u0)*(y2-y0)-(u2-u0)*(y1-y0))/det; b = ((u2-u0)*(x1-x0)-(u1-u0)*(x2-x0))/det
    c = ((v1-v0)*(y2-y0)-(v2-v0)*(y1-y0))/det; d = ((v2-v0)*(x1-x0)-(v1-v0)*(x2-x0))/det
    def screen(U, V):
        D = a*d-b*c; du, dv = U-u0, V-v0
        return round(x0+(d*du-b*dv)/D), round(y0+(-c*du+a*dv)/D)
    print('cal', cal, flush=True)
    # The box's edge: x in [-20, 20] at the sketch's v = -15 or +15 (which one the frame says).
    for target in [(10.0, -15.0), (10.0, 15.0)]:
        xx, yy = screen(*target)
        def named():
            w.rc('mouse', 'k=move', f'x={xx+1}', f'y={yy}', 'wait=1'); w.rc('mouse', 'k=move', f'x={xx}', f'y={yy}', 'wait=1')
            st = w.status() or ''
            return st if 'goes on' in st or 'Edge' in st or 'edge' in st else None
        got = next((st for st in (named() for _ in range(40)) if st), None)
        print('hover', target, (xx, yy), got or ('nothing named after 40 hovers: ' + str(w.status())), flush=True)
        if not got: w.rc('grab', f'out={WORK}/ties-hover.png'); continue
        if 'goes on' in (w.status() or '') and ('Edge' in w.status() or 'edge' in w.status()):
            w.rc('mouse', 'k=click', f'x={xx}', f'y={yy}', 'wait=1'); print('click', w.status())
            break
    w.key('Escape'); w.press('Finish Sketch'); w.settled()
    s = json.loads(json.dumps(w.save()['items'][0]['sketch']))
    pt = s['points'][-1]; print('saved point', pt, 'ties', [k for k in s.get('constraints', []) if pt['id'] in (k.get('point'), k.get('a'), k.get('b'))], 'part_curves', s.get('part_curves'), flush=True)
    w.press('Box 1'); i = fields(w).index('30'); enter(w, i, '40'); w.settled()
    print('deeper ->', w.status(), flush=True)
    w.press('Sketch 1'); print('sketch panel', w.texts('moved', 'projection', 'reference', 'tied', 'fail')[:5])
    w.press('Edit Sketch'); print('edit notice', w.status(), flush=True); w.press('Finish Sketch'); w.settled()
    s = w.save()['items'][0]['sketch']; print('after deeper point', [p for p in s['points'] if p['id'] == pt['id']], flush=True)
    w.press('Undo'); w.settled(); print('undo ->', w.status())
    s = w.save()['items'][0]['sketch']; print('after undo point', [p for p in s['points'] if p['id'] == pt['id']], flush=True)
