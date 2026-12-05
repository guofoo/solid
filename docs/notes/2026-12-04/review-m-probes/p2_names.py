import sys, json, re, shutil, math
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
# A cylinder r 10 h 20 (top at y 20), Fillet 1 r 2 on its top rim, Hole 1 d 4 depth 5 at the top's centre,
# Fillet 2 r 1 on its bottom rim. Delete Fillet 1: the Hole stays on the top, whole again.
def doc(path):
    write_doc(path, [
        item(1, 'Cylinder 1', shape=dict(type='cylinder', radius=10.0, height=20.0), position=[0.0, 10.0, 0.0]),
        item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[10.0, 20.0, 0.0]])),
        item(3, 'Hole 1', hole=dict(source=2, diameter=4.0, depth=5.0, at=dict(point=[0.0, 20.0, 0.0], normal=[0.0, 1.0, 0.0]))),
        item(4, 'Fillet 2', fillet=dict(source=3, radius=1.0, edges=[[10.0, 0.0, 0.0]])),
    ])
c = 2*(10-3*math.pi)/(12-3*math.pi)
def ring(r, R=10.):  # a fillet of radius r on the rim of a cylinder of radius R
    c = r*(10-3*math.pi)/(12-3*math.pi)
    return 2*math.pi*(R-c)*(r*r-math.pi*r*r/4)
cyl = math.pi*100*20; hole = math.pi*4*5
print('hand: cylinder', cyl, 'fillet2', ring(2), 'fillet1', ring(1), 'hole', hole)
print('hand: all', cyl-ring(2)-ring(1)-hole, 'without Fillet 1', cyl-ring(1)-hole)
for case in sys.argv[1:] or ['plain', 'edges-open']:
    path = WORK/f'names-{case}.solid'; doc(path)
    with opened(path, f'names-{case}') as w:
        w.press('Iso'); w.settled(); print(case, 'opened', w.status())
        w.pressp('Fillet 2'); print(case, 'all', w.exact(), w.texts('centre'))
        if case == 'edges-open':
            w.press('Edges'); w.until('edges ready', lambda: 'Click an edge' in (w.status() or ''))
            print(case, 'Edges on Fillet 2 open')
        w.pressp('Fillet 1'); w.press('Delete'); print(case, 'Delete ->', w.status(), [b for b in w.buttons() if b.startswith('Delete ') or b == 'Cancel'])
        if 'Cancel' in w.buttons(): print(case, 'question', w.texts('?'))
        w.settled(); print(case, 'after', w.status())
        print(case, 'tree', [b for b in w.buttons() if re.match(r'(Cylinder|Fillet|Hole) \d', b)])
        last = [b for b in w.buttons() if re.match(r'(Fillet 2|Hole 1|Fillet 1)', b)]
        w.pressp('Fillet 2' if any(b.startswith('Fillet 2') for b in last) else 'Hole 1'); print(case, 'volume', w.exact(), w.texts('centre'))
        d = w.save(); print('NAMES', case, [(i['name']) for i in d['items']], flush=True)
