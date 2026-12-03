# For each edit of a sketch that is not fully fixed (new build), report whether a construction
# curve's point, a Fix'ed point or the dimension's reference moved.
import sys, re, json
F = sys.argv[1]
base, curves, cons = {}, {}, {}
def pts(tokens):
    d = {}
    for tok in [t for t in tokens if t.count(":") == 2]:
        i, x, y = tok.split(':'); d[int(i)] = (float(x), float(y))
    return d
constr_curves = {}
def load_construction(path):
    if path in constr_curves: return constr_curves[path]
    out = {}
    try:
        doc = json.load(open(path))
    except Exception:
        constr_curves[path] = out; return out
    def walk(o):
        if isinstance(o, dict):
            if 'curves' in o and isinstance(o['curves'], list) and 'points' in o:
                ids = [c.get('id') for c in o['curves'] if isinstance(c, dict) and c.get('construction')]
                out.setdefault('all', []).append(ids)
            for v in o.values(): walk(v)
        elif isinstance(o, list):
            for x in o: walk(x)
    walk(doc); constr_curves[path] = out; return out
summary = {}
for line in open(F):
    p = line.rstrip('\n').split(' ')
    if p[0] == 'B': base[(p[1], p[2])] = pts(p[3:])
    elif p[0] == 'C': curves[(p[1], p[2])] = line.split(' ', 3)[3]
    elif p[0] == 'K': cons[(p[1], p[2])] = line.split(' ', 3)[3]
    elif p[0] == 'E' and p[1] == 'UNDER' and ' OK ' in line:
        key = (p[2], p[3])
        m = re.search(r' OK (\S+) cpu=\S+ (.*)$', line)
        after = pts(m.group(2).split(' '))
        b = base[key]
        moved = {i for i in after if i in b and abs(after[i][0]-b[i][0]) + abs(after[i][1]-b[i][1]) > 1e-9}
        # Fixed points
        fixed = {int(x) for x in re.findall(r'Fix\((\d+)\)', cons[key])}
        # Reference of the dimension
        c = re.search(r'(\d+(?:\.\d+)?) (\w+\(.*?\)) OK', line)
        constraint = line.split(' ')[7] if False else re.search(r' (1\.1|0\.9) (.*?) OK ', line).group(2)
        ref = set()
        mm = re.match(r'Distance\((\d+), (\d+)', constraint)
        if mm: ref = {int(mm.group(2))}
        mm = re.match(r'(DistanceToLine|DiameterToLine|Angle)\((\d+), (\d+)', constraint)
        line_ref = int(mm.group(3)) if mm else None
        # curve points of a referenced line
        curve_pts = {}
        for cm in re.finditer(r'\((\d+), Line \{ a: (\d+), b: (\d+) \}\)', curves[key]):
            curve_pts[int(cm.group(1))] = {int(cm.group(2)), int(cm.group(3))}
        if line_ref in curve_pts: ref |= curve_pts[line_ref]
        bad = []
        if moved & fixed: bad.append(f"fixed {sorted(moved & fixed)}")
        if moved & ref: bad.append(f"reference {sorted(moved & ref)}")
        name = p[2].split('/')[-1]
        if bad:
            print(f"UNDER-MOVE {name} s{p[3]} c{p[4]} x{p[5]} {constraint[:40]} moved {len(moved)} : {'; '.join(bad)}")
        summary['edits'] = summary.get('edits', 0) + 1
print(summary)
