#!/usr/bin/python3
# Review CU, third read: an independent hand figure of the whole tangent run (side edge,
# the Fillet's arc on the +X wall, the bottom +X edge) of the flat Loft 16x8 -> 30x15 over 40
# with a Fillet R=2 on the bottom +Z edge, cut at Size along each face.
# Method: dV = A(s) (1 - kappa c.N) ds along the run (section in the run's normal plane),
# straight pieces closed by their end faces through the section centroid line.
# The leg on the Fillet: its trace in the normal plane; endpoint at chord 1 ("chord") or at
# arc length 1 along the trace ("arc"); the section is the triangle plus the sliver between
# the trace and its chord.
import sys
from math import *

S = float(sys.argv[1]) if len(sys.argv) > 1 else 1.0
a, b = 7 / 40, 3.5 / 40
u, w = hypot(1, a), hypot(1, b)
zc = 4 + 2 * b - 2 * w
phimax = acos(b / w)
ytan = 2 - 2 * cos(phimax)

def sub(p, q): return [p[i] - q[i] for i in range(3)]
def add(p, q): return [p[i] + q[i] for i in range(3)]
def mul(p, s): return [x * s for x in p]
def dot(p, q): return sum(p[i] * q[i] for i in range(3))
def cross(p, q): return [p[1]*q[2]-p[2]*q[1], p[2]*q[0]-p[0]*q[2], p[0]*q[1]-p[1]*q[0]]
def norm(p): return sqrt(dot(p, p))
def unit(p): return mul(p, 1 / norm(p))

n1 = unit([1, -a, 0])
def P(f): y = 2 - 2 * cos(f); return [8 + a * y, y, zc + 2 * sin(f)]
def dP(f): return [2 * a * sin(f), 2 * sin(f), 2 * cos(f)]
def ddP(f): return [2 * a * cos(f), 2 * cos(f), -2 * sin(f)]

def section(f, mode):
    p, T = P(f), unit(dP(f))
    m = unit(cross(T, n1))
    if dot(m, [0, 2 * cos(f), -2 * sin(f)]) < 0: m = mul(m, -1)
    Q1 = add(p, mul(m, S))
    # trace of the cylinder in the normal plane, parameterised by x going down from p
    def theta_at(x, th):
        for _ in range(60):
            g = T[0] * (x - p[0]) + T[1] * (2 - 2 * cos(th) - p[1]) + T[2] * (zc + 2 * sin(th) - p[2])
            dg = T[1] * 2 * sin(th) + T[2] * 2 * cos(th)
            th -= g / dg
        return th
    def X(x, th): return [x, 2 - 2 * cos(th), zc + 2 * sin(th)]
    pts, th, x, run = [p], f, p[0], 0.0
    h = S / 4000
    while True:
        x2 = x - h
        th2 = theta_at(x2, th)
        q = X(x2, th2)
        step = norm(sub(q, pts[-1]))
        if mode == "arc" and run + step >= S:
            t = (S - run) / step
            q = add(pts[-1], mul(sub(q, pts[-1]), t)); pts.append(q); break
        if mode == "chord" and norm(sub(q, p)) >= S:
            # bisection back to chord exactly S
            lo, hi, tlo = x, x2, th
            for _ in range(80):
                mid = (lo + hi) / 2
                tm = theta_at(mid, tlo)
                if norm(sub(X(mid, tm), p)) < S: lo, tlo = mid, tm
                else: hi = mid
            pts.append(X(lo, tlo)); break
        run += step; pts.append(q); x, th = x2, th2
    Q2 = pts[-1]
    # polygon p -> Q1 -> Q2 -> (trace back) -> p, in normal-plane coordinates (e1=m, e2=T x m)
    e1, e2 = m, unit(cross(T, m))
    poly = [p, Q1] + pts[::-1][:-1]
    c2 = [(dot(sub(q, p), e1), dot(sub(q, p), e2)) for q in poly]
    A = cx = cy = 0.0
    for i in range(len(c2)):
        (x0, y0), (x1, y1) = c2[i], c2[(i + 1) % len(c2)]
        cr = x0 * y1 - x1 * y0
        A += cr; cx += (x0 + x1) * cr; cy += (y0 + y1) * cr
    A /= 2; cx /= 6 * A; cy /= 6 * A
    c = add(mul(e1, cx), mul(e2, cy))
    return abs(A), c, p, T

def arc_part(mode, n=400):
    tot = 0.0
    hgt = phimax / n
    for i in range(n + 1):
        f = i * hgt
        A, c, p, T = section(f, mode)
        d1, d2 = dP(f), ddP(f)
        sp = norm(d1)
        kN = mul(sub(d2, mul(T, dot(d2, T))), 1 / sp ** 2)   # curvature vector
        val = A * (1 - dot(c, kN)) * sp
        wgt = 1 if i in (0, n) else (4 if i % 2 else 2)
        tot += wgt * val
    return tot * hgt / 3

# side edge: from the normal plane at P(phimax) up to the top face y=40
e = unit([7, 40, 3.5])
n2 = unit([0, -b, 1])
def straight(edge_dir, nf1, nf2, inward):
    t1 = unit(cross(nf1, edge_dir)); t1 = t1 if dot(t1, inward[0]) > 0 else mul(t1, -1)
    t2 = unit(cross(nf2, edge_dir)); t2 = t2 if dot(t2, inward[1]) > 0 else mul(t2, -1)
    A = 0.5 * norm(cross(mul(t1, S), mul(t2, S)))
    c = mul(add(t1, t2), S / 3)
    return A, c
As, cs = straight(e, n1, n2, ([0, 0, -1], [-1, 0, 0]))
p0 = P(phimax)
side = As * (40 - (p0[1] + cs[1])) / e[1]
# bottom edge: direction -z, faces bottom (normal -y) and +X wall; from z=zc to the -Z wall z=-(4+b y)
Ab, cb = straight([0, 0, -1], [0, -1, 0], n1, ([-1, 0, 0], [0, 1, 0]))
bottom = Ab * (zc + 4 + b * cb[1])   # centroid line from z = zc + cb_z (cb_z = 0) down to the wall
print(f"S={S} ytan={ytan:.6f} phimax={degrees(phimax):.6f}")
print(f"side {side:.9f} (A={As:.9f}) bottom {bottom:.9f} (A={Ab:.9f})")
for mode in ("chord", "arc"):
    ar = arc_part(mode)
    ar2 = arc_part(mode, 800)
    tot = side + bottom + ar2
    print(f"{mode}: arc {ar2:.9f} (n400 {ar:.9f}) total removal {tot:.9f} body {10895.396299585 - tot:.9f}")
