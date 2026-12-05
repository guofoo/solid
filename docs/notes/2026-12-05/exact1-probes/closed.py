# Closed form of the lever's web sketch (Sketch 1): centres (0,0) and (d,0) (point 2 fixed at the
# origin, point 1 coincident with it, point 3 on the x guide at distance d), radii r1, r2 typed,
# the two sides tangent to both: sin a = (r1 - r2)/d; tangent points (r sin a, +-r cos a) about
# each centre. Sketch 2: the boss centre coincident with the origin, radius typed. Decimal, 50 digits.
import json, sys
from decimal import Decimal as D, getcontext
getcontext().prec = 50
def dec(x): return D(repr(x)) if isinstance(x, float) else D(x)
for path in sys.argv[1:]:
    doc = json.load(open(path)); print('==', path)
    items = [i for i in doc['items'] if 'sketch' in i]
    s = items[0]['sketch']
    cons = s['constraints']
    r1 = dec([c for c in cons if c['type']=='radius' and c['curve']==1][0]['value'])
    r2 = dec([c for c in cons if c['type']=='radius' and c['curve']==2][0]['value'])
    d = dec([c for c in cons if c['type']=='distance'][0]['value'])
    sa = (r1 - r2) / d; ca = (1 - sa*sa).sqrt()
    ideal = {1: (D(0), D(0)), 2: (D(0), D(0)), 3: (d, D(0)), 6: (r1*sa, r1*ca), 9: (r1*sa, -r1*ca), 7: (d + r2*sa, r2*ca), 8: (d + r2*sa, -r2*ca)}
    pts = {p['id']: p['at'] for p in s['points']}
    worst = D(0)
    for k, (x, y) in sorted(ideal.items()):
        sx, sy = pts[k]
        dx, dy = dec(sx) - x, dec(sy) - y
        worst = max(worst, abs(dx), abs(dy))
        print(f"  Sketch 1 point {k}: stored ({sx!r}, {sy!r}) closed ({float(x)!r}, {float(y)!r}) diff ({float(dx):.3e}, {float(dy):.3e})")
    print(f"  Sketch 1 worst coordinate off its closed form: {float(worst):.3e}")
    if len(items) > 1:
        s2 = items[1]['sketch']; p2 = {p['id']: p['at'] for p in s2['points']}
        circ = [c for c in s2['curves'] if c['type']=='circle'][0]
        c = p2[circ['center']]
        print(f"  Sketch 2 boss centre {c!r} (closed form (0, 0)); radius {circ['radius']!r}")
