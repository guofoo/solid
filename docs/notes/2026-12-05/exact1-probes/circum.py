# Closed forms and the kernel's view of a lever sketch: exact rational circumcentres of the
# three points the engine hands the kernel (start, through, end) for each arc.
import json, sys, math
from fractions import Fraction as F
from decimal import Decimal as D, getcontext
getcontext().prec = 50

def through(c, a, b, cw):
    r = math.hypot(a[0]-c[0], a[1]-c[1])
    s = math.atan2(a[1]-c[1], a[0]-c[0]); e = math.atan2(b[1]-c[1], b[0]-c[0])
    sign = -1.0 if cw else 1.0
    sweep = sign * math.fmod((e - s) * sign, math.tau)
    if sweep * sign < 0: sweep += sign * math.tau  # rem_euclid
    t = s + sweep / 2.0
    return (c[0] + r*math.cos(t), c[1] + r*math.sin(t))

def circum(p, q, r):
    (ax, ay), (bx, by), (cx, cy) = [(F(x), F(y)) for x, y in (p, q, r)]
    d = 2*(ax*(by-cy) + bx*(cy-ay) + cx*(ay-by))
    ux = ((ax*ax+ay*ay)*(by-cy) + (bx*bx+by*by)*(cy-ay) + (cx*cx+cy*cy)*(ay-by)) / d
    uy = ((ax*ax+ay*ay)*(cx-bx) + (bx*bx+by*by)*(ax-cx) + (cx*cx+cy*cy)*(bx-ax)) / d
    return ux, uy

def fl(x): return float(x)

for path in sys.argv[1:]:
    doc = json.load(open(path))
    print('==', path)
    for item in doc['items']:
        s = item.get('sketch')
        if not s: continue
        pts = {p['id']: tuple(p['at']) for p in s['points']}
        for c in s['curves']:
            if c['type'] == 'arc':
                ctr, a, b = pts[c['center']], pts[c['start']], pts[c['end']]
                t = through(ctr, a, b, c['clockwise'])
                ux, uy = circum(a, t, b)
                ra = math.hypot(a[0]-ctr[0], a[1]-ctr[1]); rb = math.hypot(b[0]-ctr[0], b[1]-ctr[1])
                print(f"  {item['name']} arc {c['id']}{' (construction)' if c.get('construction') else ''}: stored centre {ctr!r}; |start-c| {ra!r} |end-c| {rb!r} (ends differ {rb-ra:.3e})")
                print(f"      kernel circle through (start, through, end): centre ({fl(ux)!r}, {fl(uy)!r}), moved {math.hypot(fl(ux)-ctr[0], fl(uy)-ctr[1]):.3e} from the stored centre")
            elif c['type'] == 'circle':
                print(f"  {item['name']} circle {c['id']}: centre {pts[c['center']]!r} radius {c['radius']!r}")
