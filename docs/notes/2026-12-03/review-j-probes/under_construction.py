import sys, re, json
F = sys.argv[1]
def pts(tokens):
    d = {}
    for tok in [t for t in tokens if t.count(':') == 2]:
        i, x, y = tok.split(':'); d[int(i)] = (float(x), float(y))
    return d
def construction_points(path):
    try: doc = json.load(open(path))
    except Exception: return []
    out = []
    def walk(o):
        if isinstance(o, dict):
            if isinstance(o.get('curves'), list) and 'points' in o:
                s = set()
                for c in o['curves']:
                    if isinstance(c, dict) and c.get('construction'):
                        for k in ('a', 'b', 'center', 'start', 'end'):
                            if k in c: s.add(c[k])
                out.append(s)
            for v in o.values(): walk(v)
        elif isinstance(o, list):
            for x in o: walk(x)
    walk(doc); return out
base = {}; cache = {}
n = 0; flagged = 0
for line in open(F):
    p = line.rstrip('\n').split(' ')
    if p[0] == 'B': base[(p[1], p[2])] = pts(p[3:])
    elif p[0] == 'E' and p[1] == 'UNDER' and ' OK ' in line:
        key = (p[2], p[3]); n += 1
        after = pts(line.split(' OK ')[1].split(' ')[2:])
        b = base[key]
        moved = {i for i in after if i in b and abs(after[i][0]-b[i][0]) + abs(after[i][1]-b[i][1]) > 1e-7}
        if p[2] not in cache: cache[p[2]] = construction_points(p[2])
        cps = set().union(*cache[p[2]]) if cache[p[2]] else set()
        # Only meaningful when the file has a single sketch; otherwise ids overlap; report the union conservatively.
        hit = moved & cps
        if hit and len(cache[p[2]]) == 1:
            flagged += 1
            dmax = max(abs(after[i][0]-b[i][0]) + abs(after[i][1]-b[i][1]) for i in hit)
            cname = line.split(' OK ')[0].split(' ', 7)[7][:40]
            print(f"CONSTRUCTION-MOVED {p[2].split('/')[-1]} s{p[3]} c{p[4]} x{p[5]} {cname} points {sorted(hit)} by {dmax:.4f}")
print("under edits", n, "flagged", flagged)
