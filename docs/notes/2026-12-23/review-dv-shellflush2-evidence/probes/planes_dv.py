"""Review DV: hand figures of mitred Shells of planar parts, written independently.

A part is a union of convex terms; each term is a list of half-spaces n.p <= d, each on a
real face plane of the part (tag 'f': a wall face, moved inward by t; tag 'o': an opened
face, not moved). The mitred cavity is the same formula with the wall planes moved by t.
Volumes by inclusion-exclusion over the terms (intersections of convex terms are convex);
areas by the derivative identity dV/dshift = area of the faces on the shifted planes,
summed over the same inclusion-exclusion. Every loop is over finite lists.
"""
import itertools, math, sys, json

EPS = 1e-9


def norm(n):
    return math.sqrt(sum(c * c for c in n))


def solve3(a, b, c):
    # planes (n, d): n.p = d
    (n1, d1), (n2, d2), (n3, d3) = a, b, c
    m = [n1, n2, n3]
    det = (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
           - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
           + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))
    if abs(det) < 1e-12:
        return None
    def rep(col, vals):
        mm = [list(r) for r in m]
        for i in range(3):
            mm[i][col] = vals[i]
        return (mm[0][0] * (mm[1][1] * mm[2][2] - mm[1][2] * mm[2][1])
                - mm[0][1] * (mm[1][0] * mm[2][2] - mm[1][2] * mm[2][0])
                + mm[0][2] * (mm[1][0] * mm[2][1] - mm[1][1] * mm[2][0]))
    v = (d1, d2, d3)
    return tuple(rep(i, v) / det for i in range(3))


def convex(planes, scale):
    """planes: list of (n unit, d, key). Returns volume and {key: area}."""
    # dedupe identical planes
    uniq = {}
    for n, d, key in planes:
        k = (round(n[0], 12), round(n[1], 12), round(n[2], 12))
        if k in uniq:
            if d < uniq[k][1]:
                uniq[k] = (n, d, key)
        else:
            uniq[k] = (n, d, key)
    pl = list(uniq.values())
    tol = 1e-9 * scale
    verts = []
    for a, b, c in itertools.combinations(range(len(pl)), 3):
        p = solve3((pl[a][0], pl[a][1]), (pl[b][0], pl[b][1]), (pl[c][0], pl[c][1]))
        if p is None:
            continue
        if all(sum(n[i] * p[i] for i in range(3)) <= d + tol for n, d, _ in pl):
            if not any(max(abs(p[i] - q[i]) for i in range(3)) < tol for q in verts):
                verts.append(p)
    if len(verts) < 4:
        return 0.0, {}
    cx = [sum(v[i] for v in verts) / len(verts) for i in range(3)]
    vol = 0.0
    areas = {}
    for n, d, key in pl:
        on = [v for v in verts if abs(sum(n[i] * v[i] for i in range(3)) - d) <= tol]
        if len(on) < 3:
            continue
        c = [sum(v[i] for v in on) / len(on) for i in range(3)]
        # basis in plane
        a0 = [1, 0, 0] if abs(n[0]) < 0.9 else [0, 1, 0]
        u = [n[1] * a0[2] - n[2] * a0[1], n[2] * a0[0] - n[0] * a0[2], n[0] * a0[1] - n[1] * a0[0]]
        un = norm(u); u = [x / un for x in u]
        w = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]]
        pts = sorted(on, key=lambda v: math.atan2(sum((v[i] - c[i]) * w[i] for i in range(3)),
                                                    sum((v[i] - c[i]) * u[i] for i in range(3))))
        area = 0.0
        for i in range(len(pts)):
            p, q = pts[i], pts[(i + 1) % len(pts)]
            pu = [sum((p[k] - c[k]) * u[k] for k in range(3)), sum((p[k] - c[k]) * w[k] for k in range(3))]
            qu = [sum((q[k] - c[k]) * u[k] for k in range(3)), sum((q[k] - c[k]) * w[k] for k in range(3))]
            area += pu[0] * qu[1] - pu[1] * qu[0]
        area = abs(area) / 2
        h = d - sum(n[i] * cx[i] for i in range(3))
        vol += area * h / 3
        areas[key] = areas.get(key, 0.0) + area
    if vol <= 1e-12 * scale ** 3:
        return 0.0, {}
    return vol, areas


def union(terms, scale):
    """terms: list of lists of (n unit, d, key, tag). Returns V, A_tagged {tag: area}."""
    V = 0.0
    A = {}
    for r in range(1, len(terms) + 1):
        sign = 1 if r % 2 else -1
        for sub in itertools.combinations(terms, r):
            planes = [(n, d, (key, tag)) for t in sub for (n, d, key, tag) in t]
            v, areas = convex(planes, scale)
            V += sign * v
            for (key, tag), a in areas.items():
                A[tag] = A.get(tag, 0.0) + sign * a
    return V, A


def H(n, d, key, tag='f'):
    l = norm(n)
    return (tuple(c / l for c in n), d / l, key, tag)


def moved(terms, t):
    return [[(n, d - t if tag == 'f' else d, key, tag) for (n, d, key, tag) in term] for term in terms]


def shift(terms, o, k):
    """Scale by k then translate by o: n.p <= d becomes n.(p-o)/k <= d."""
    return [[(n, k * d + sum(n[i] * o[i] for i in range(3)), key, tag) for (n, d, key, tag) in term]
            for term in terms]


def figures(terms, t, scale=1.0):
    Vs, As = union(terms, scale)
    Vc, Ac = union(moved(terms, t), scale)
    stock_area = As.get('f', 0.0) + As.get('o', 0.0)
    body_v = Vs - Vc
    body_a = stock_area - Ac.get('o', 0.0) + Ac.get('f', 0.0)
    return dict(stockV=Vs, stockA=stock_area, V=body_v, A=body_a, cavV=Vc)


def point(planes, t):
    """Intersection of three moved planes (H tuples)."""
    pl = [(n, d - t if tag == 'f' else d) for (n, d, key, tag) in planes]
    return solve3(*pl)
