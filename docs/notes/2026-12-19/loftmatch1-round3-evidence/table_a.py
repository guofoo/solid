# loftmatch1 round 3, table A: each generated pick against main's old joining (worked out here,
# independently of the engine), the edge from the same corner now, and the finish built there.
import math, cmath, csv, sys
G = sys.argv[1]

def turned(w, h, deg, at=(0, 0)):
    r = cmath.exp(1j * math.radians(deg))
    return [complex(x, y) * r + complex(*at) for x, y in [(-w/2, -h/2), (w/2, -h/2), (w/2, h/2), (-w/2, h/2)]]
sq = lambda d: turned(30, 30, d)
STOCKS = {
    'sq10': [(0, sq(0)), (25, sq(10))],
    'sq20': [(0, sq(0)), (25, sq(20))],
    'sq30': [(0, sq(0)), (25, sq(30))],
    'sq20off': [(0, sq(0)), (25, turned(30, 30, 20, (8, 5)))],
    'rect15': [(0, turned(40, 20, 0)), (25, turned(20, 20, 15))],
    'broken': [(0, [complex(*p) for p in [(-20, -10), (0, -10), (20, -10), (20, 10), (-20, 10)]]), (25, turned(20, 20, 0))],
    'slope': [(0, turned(40, 20, 0)), (12.5, turned(30, 20, 0)), (25, turned(20, 20, 0))],
    'tilt': [(0, turned(40, 20, 0)), (25, turned(20, 20, 1e-5))],
    'three': [(0, sq(0)), (12.5, sq(10)), (25, sq(20))],
    'four': [(0, sq(0)), (25/3, sq(10)), (50/3, sq(20)), (25, sq(65))],
}

def area(p): return sum((a.conjugate() * b).imag for a, b in zip(p, p[1:] + p[:1])) / 2
def centroid(p): return sum((a + b) * (a.conjugate() * b).imag for a, b in zip(p, p[1:] + p[:1])) / (6 * area(p))
def corners(p):
    out = []
    for i in range(len(p)):
        u, v = p[i] - p[i-1], p[(i+1) % len(p)] - p[i]
        s = (u.conjugate() * v).imag / (abs(u) * abs(v)); c = (u.conjugate() * v).real / (abs(u) * abs(v))
        if abs(s) > 1e-9 or c < 0: out.append(i)
    return out

# The old rule: started where the ray +x from the area centroid leaves the outline, sampled at
# the same perimeter fractions on every section.
def started(p):
    c = centroid(p); n = len(p); best = None
    for i in range(n):
        a, b = p[i], p[(i+1) % n]
        if (a.imag <= c.imag) != (b.imag <= c.imag):
            x = a.real + (c.imag - a.imag) / (b.imag - a.imag) * (b.real - a.real)
            if x > c.real and (best is None or x > best[0]): best = (x, i)
    x, i = best; seam = complex(x, c.imag)
    near = lambda q: abs(q - seam) <= 1e-9 * (1 + abs(seam.real) + abs(seam.imag))
    if near(p[i]): return [p[(i + k) % n] for k in range(n)]
    out = [] if near(p[(i+1) % n]) else [seam]
    return out + [p[(i + 1 + k) % n] for k in range(n)]
def fractions(r):
    t = [0]
    for a, b in zip(r, r[1:] + r[:1]): t.append(t[-1] + abs(b - a))
    return [x / t[-1] for x in t]
def at(r, f, u):
    for k in range(len(r)):
        if f[k] <= u <= f[k+1] and f[k+1] > f[k]:
            return r[k] + (r[(k+1) % len(r)] - r[k]) * ((u - f[k]) / (f[k+1] - f[k]))
    return r[0]

def least(p, q):
    c = [v - centroid(p) for v in p]; d = [v - centroid(q) for v in q]; n = len(c)
    sums = [sum(abs(c[i] - d[(i+k) % n])**2 for i in range(n)) for k in range(n)]
    turn = [sum((c[i].conjugate() * d[(i+k) % n]).imag for i in range(n)) for k in range(n)]
    size = sum(abs(v)**2 for v in c + d); best = 0
    for k in range(1, n):
        if sums[k] < sums[best] - 1e-9 * size or (sums[k] <= sums[best] + 1e-9 * size and turn[k] > turn[best]): best = k
    return best

def seg_dist(p, a, b):
    d = [b[k] - a[k] for k in range(3)]; dd = sum(x*x for x in d)
    t = sum((p[k] - a[k]) * d[k] for k in range(3)) / dd
    q = [a[k] + d[k] * t for k in range(3)]
    return math.dist(p, q), t

def analyse(name, p):
    secs = STOCKS[name]
    rings = [started(s) for _, s in secs]; fr = [fractions(r) for r in rings]
    cs = [corners(s) for _, s in secs]
    cpts = [[s[i] for i in c] for (_, s), c in zip(secs, cs)]
    keys = []
    for k in range(len(secs) - 1):
        us = sorted(set([round(u, 12) for u in fr[k][:-1] + fr[k+1][:-1]]))
        for u in us:
            a, b = at(rings[k], fr[k], u), at(rings[k+1], fr[k+1], u)
            A, B = (a.real, a.imag, secs[k][0]), (b.real, b.imag, secs[k+1][0])
            d, t = seg_dist(p, A, B)
            if d > 1e-4 or t * math.dist(A, B) < 1e-4 or (1 - t) * math.dist(A, B) < 1e-4: continue
            for s, q, up in [(k, a, True), (k + 1, b, False)]:
                m = [j for j, c in enumerate(cpts[s]) if abs(c - q) < 1e-9]
                if m: keys.append((s, m[0], up, t, k))
    if not keys: return None
    # Each key's edge now: corner c of s to the partner corner by least turn, pair by pair.
    news = set()
    for s, c, up, t, k in keys:
        if up:
            kk = least(cpts[s], cpts[s+1]); news.add((s, c, (c + kk) % len(cpts[s+1]), t))
        else:
            kk = least(cpts[s-1], cpts[s]); news.add((s - 1, (c - kk) % len(cpts[s-1]), c, t))
    return keys, news

def chain(name, pair, ci):
    # The corner line through every section from corner ci of section `pair` (down and up).
    secs = STOCKS[name]; cpts = [[s[i] for i in corners(s)] for _, s in secs]
    idx = {pair: ci}
    for s in range(pair, len(secs) - 1): idx[s+1] = (idx[s] + least(cpts[s], cpts[s+1])) % len(cpts[s+1])
    for s in range(pair, 0, -1): idx[s-1] = (idx[s] - least(cpts[s-1], cpts[s])) % len(cpts[s-1])
    return [(s, idx[s]) for s in range(len(secs))], cpts

def removal(name, pair, ci, kind, whole):
    secs = STOCKS[name]; line, cpts = chain(name, pair, ci)
    pieces = range(len(secs) - 1) if whole else [pair]
    total = 0.; length = 0.
    for k in pieces:
        (_, i), (_, j) = line[k], line[k+1]
        L, U = cpts[k], cpts[k+1]; n = len(L); m = len(U)
        h = secs[k+1][0] - secs[k][0]
        E = (U[j] - L[i], h)
        def cross(P, E):  # P horizontal complex, E = (complex, h)
            px, py = P.real, P.imag; ex, ey, ez = E[0].real, E[0].imag, E[1]
            return (py * ez, -px * ez, px * ey - py * ex)
        N = 400; acc = 0.
        for q in range(N):
            t = (q + 0.5) / N
            Pl = (1 - t) * (L[i] - L[(i-1) % n]) + t * (U[j] - U[(j-1) % m])
            Pr = (1 - t) * (L[(i+1) % n] - L[i]) + t * (U[(j+1) % m] - U[j])
            a, b = cross(Pl, E), cross(Pr, E)
            cosphi = sum(x*y for x, y in zip(a, b)) / (math.hypot(*a) * math.hypot(*b))
            theta = math.pi - math.acos(max(-1, min(1, cosphi)))
            f = 0.25 * (1 / math.tan(theta / 2) - (math.pi - theta) / 2) if kind == 'fillet' else 0.125 * math.sin(theta)
            acc += f / N
        el = math.hypot(abs(E[0]), h)
        total += acc * el; length += el
    return total, line, cpts

def bare(name):
    secs = STOCKS[name]; v = 0.
    for (z0, p), (z1, q) in zip(secs, secs[1:]):
        P = [p[i] for i in corners(p)]; Q = [q[i] for i in corners(q)]; k = least(P, Q); R = Q[k:] + Q[:k]
        v += (z1 - z0) * (area(P) + area(Q) + area([x + y for x, y in zip(P, R)])) / 6
    return v

main = {r[0]: r for r in csv.reader(open(f'{G}/main_table.tsv'), delimiter='\t')}
branch = {r[0]: r for r in csv.reader(open(f'{G}/branch_table.tsv'), delimiter='\t')}
out = open(sys.argv[2] if len(sys.argv) > 2 else f'{G}/../round3_picks.tsv', 'w')
print('# round3_picks.tsv: Fillets and Chamfers saved by main (4ff31a9e) on every side edge of a Loft, opened on loftmatch1.', file=out)
print('# Go on only if: every corner edge\'s pick maps to exactly one new edge and builds there to its hand figure; the diagonal is not carried;', file=out)
print('# no pick that resolves today changes; the tracked corpus tests are unchanged. A pick that cannot be told, or one that lands on another', file=out)
print('# edge than the one from its corner: stop. Columns: old = the old side edges from a corner the stored point lies on (section, corner,', file=out)
print('# up/down); new = the edge from that corner now (pair, lower corner, upper corner); where = distance (mm) of the middle of what the', file=out)
print('# finish changed from that edge, and from the nearest other corner line; hand = bare hand - finish (- 100 for the Cut, - pi/2 for the Hole).', file=out)
cols = ['part', 'stock', 'pick', 'finish', 'row', 'point', 'main', 'old', 'new', 'branch', 'mesh', 'shown', 'doubt', 'written', 'step', 'hand', 'where_mm', 'other_mm', 'lands', 'written_holds', 'doubt_holds', 'bytes']
print('\t'.join(cols), file=out)
from collections import Counter
summary = Counter()
for part, r in main.items():
    if part.endswith('-bare'): continue
    name, label, kind, row = r[1], r[2], r[3], r[4]
    p = tuple(float(x) for x in r[5:8])
    mres = 'built' if r[8] in ('true', 'false') else 'refused: ' + r[12]
    b = branch[part]
    got = analyse(name, p)
    oldtxt = newtxt = ''
    rec = dict(part=part, stock=name, pick=label, finish=kind, row=row, point='%.6f,%.6f,%.6f' % p, main=mres, bytes=b[1])
    if got:
        keys, news = got
        oldtxt = ';'.join(f"s{s}c{c}{'up' if up else 'down'}" for s, c, up, t, k in keys)
        newtxt = ';'.join(f"p{k}:{i}->{j}" for k, i, j, t in sorted(news))
    rec['old'] = oldtxt or 'none'; rec['new'] = newtxt or '-'
    if b[2] != 'ok':
        rec['branch'] = 'refused: ' + b[3]
        verdict = ('not carried (on no old corner edge)' if not got else 'CORNER EDGE REFUSED')
        rec['lands'] = verdict
        summary['refused', 'on corner edge' if got else 'no corner edge', mres.split(':')[0]] += 1
        print('\t'.join(str(rec.get(c, '')) for c in cols), file=out); continue
    rec['branch'] = 'built'
    exact, mesh, shown, doubt, written, step = b[3], float(b[4]), float(b[5]), float(b[6]), float(b[7]), float(b[8])
    cpos = tuple(float(x) for x in b[9:12])
    rec.update(mesh='%.6f' % mesh, shown='%.6f' % shown, doubt='%.6f' % doubt, written=b[7], step=b[8])
    if not got or len(news) != 1:
        rec['lands'] = 'CANNOT BE TOLD' if got else 'built without carry (resolves today)'
        summary['built', 'told' if not got else 'untold'] += 1
        print('\t'.join(str(rec.get(c, '')) for c in cols), file=out); continue
    (k, i, j, t), = news
    whole = len(STOCKS[name]) > 2
    rem, line, cpts = removal(name, k, i, kind, whole)
    hand = bare(name) - rem - (100 if row == 'cut' else math.pi / 2 if row == 'hole' else 0)
    secs = STOCKS[name]
    def polyline(line):
        return [(cpts[s][c].real, cpts[s][c].imag, secs[s][0]) for s, c in line]
    pts = polyline(line)
    def dist_line(q, pts):
        return min(seg_dist_clamped(q, a, b2) for a, b2 in zip(pts, pts[1:]))
    def seg_dist_clamped(q, a, b2):
        d, t = seg_dist(q, a, b2); t = max(0, min(1, t))
        return math.dist(q, [a[m] + (b2[m] - a[m]) * t for m in range(3)])
    where = dist_line(cpos, pts)
    others = []
    for c2 in range(len(cpts[0])):
        l2, _ = chain(name, 0, c2)
        if l2 == line: continue
        others.append(dist_line(cpos, polyline(l2)))
    other = min(others)
    rec.update(hand='%.6f' % hand, where_mm='%.4f' % where, other_mm='%.4f' % other)
    lands = where < 1.0 and where < other
    rec['lands'] = 'on the edge from its corner' if lands else 'ANOTHER EDGE'
    wh = abs(written - hand) <= step + 1e-8; dh = abs(shown - hand) <= doubt + 1e-8
    rec['written_holds'] = wh; rec['doubt_holds'] = dh
    summary['built', 'lands' if lands else 'ANOTHER', 'written ' + str(wh), 'doubt ' + str(dh)] += 1
    print('\t'.join(str(rec.get(c, '')) for c in cols), file=out)
print('# summary: ' + '; '.join(f"{' / '.join(k)}: {v}" for k, v in sorted(summary.items())), file=out)
for k, v in sorted(summary.items()): print(k, v)
