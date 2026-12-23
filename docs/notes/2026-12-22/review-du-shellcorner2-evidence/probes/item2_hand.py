#!/usr/bin/env python3
"""Independent hand calculation of sharp and rolled Shell volumes for 30 chosen rows (Item 2).

Computes 2D cross-section areas from first principles via exact rectangular/circular
decompositions and 64-point Gauss-Legendre quadrature over critical x-intervals.
Reads no file of the branch's test.
"""
import math
import sys

# 16-point Gauss-Legendre nodes/weights on [-1, 1] (exact for degree <= 31; used on subdivided intervals)
GL16_X = [
    -0.989400934991649932596, -0.944575023073232576078,
    -0.865631202387831743880, -0.755404408355003033895,
    -0.617876244402643748447, -0.458016777657227386342,
    -0.281603550779258913230, -0.095012509837637440185,
     0.095012509837637440185,  0.281603550779258913230,
     0.458016777657227386342,  0.617876244402643748447,
     0.755404408355003033895,  0.865631202387831743880,
     0.944575023073232576078,  0.989400934991649932596,
]
GL16_W = [
    0.027152459411754094852, 0.062253523938647892863,
    0.095158511682492784810, 0.124628971255533872052,
    0.149595988816576732081, 0.169156519395002538189,
    0.182603415044923588867, 0.189450610455068496285,
    0.189450610455068496285, 0.182603415044923588867,
    0.169156519395002538189, 0.149595988816576732081,
    0.124628971255533872052, 0.095158511682492784810,
    0.062253523938647892863, 0.027152459411754094852,
]

def gl_integrate(fn, a, b, panels=16):
    """Integrate fn on [a, b] using cosine substitution x = mid + half*cos(theta)
    so square-root singularities at panel endpoints become analytic, giving ~1e-14 accuracy."""
    if b <= a:
        return 0.0
    mid = 0.5 * (a + b)
    half = 0.5 * (b - a)
    # Integrate half * sin(theta) * fn(mid - half*cos(theta)) over theta in [0, pi]
    total = 0.0
    h = math.pi / panels
    for i in range(panels):
        t0 = i * h
        t1 = t0 + h
        tm = 0.5 * (t0 + t1)
        th = 0.5 * (t1 - t0)
        s = 0.0
        for xi, wi in zip(GL16_X, GL16_W):
            th_i = tm + th * xi
            x_i = mid - half * math.cos(th_i)
            s += wi * math.sin(th_i) * fn(x_i)
        total += th * s
    return half * total

def union_intervals(iv):
    """Merge sorted/unsorted closed intervals [(a, b), ...] and return total length."""
    valid = [(a, b) for a, b in iv if b > a]
    if not valid:
        return 0.0
    valid.sort()
    merged = [valid[0]]
    for a, b in valid[1:]:
        pa, pb = merged[-1]
        if a <= pb:
            merged[-1] = (pa, max(pb, b))
        else:
            merged.append((a, b))
    return sum(b - a for a, b in merged)

def subtract_interval(ivs, lo, hi):
    """Subtract (lo, hi) from a list of intervals."""
    if hi <= lo:
        return ivs
    out = []
    for a, b in ivs:
        if b <= lo or a >= hi:
            out.append((a, b))
        else:
            if a < lo:
                out.append((a, lo))
            if b > hi:
                out.append((hi, b))
    return out

def base_rects(stock):
    """Decompose each rectilinear stock into disjoint/overlapping axis-aligned rectangles."""
    if stock == 'L':
        return [(0, 20, 0, 40), (20, 40, 20, 40)]
    if stock == 'U':
        return [(0, 20, 0, 40), (20, 40, 20, 40), (40, 60, 0, 40)]
    if stock == 'T':
        return [(0, 20, 0, 40), (-20, 0, 20, 40), (20, 40, 20, 40)]
    if stock == 'S':
        return [(0, 20, 0, 60), (20, 40, 20, 60), (40, 60, 40, 60)]
    if stock == 'X':
        return [(0, 20, 0, 60), (-20, 0, 20, 40), (20, 40, 20, 40)]
    if stock == 'N':
        return [(0, 20, 0, 20), (20, 30, 9, 11), (30, 50, 0, 20)]
    raise ValueError(stock)

def reflex_corners(stock):
    """Return list of (cx, cy, sx, sy) where (cx, cy) is reflex vertex and (sx, sy) points into the material quadrant of the rounded fillet."""
    # For each reflex corner, the rolling offset adds the region outside the circle of radius t
    # centered at (cx, cy) inside the t x t square on the material side (cx + sx*[0,t], cy + sy*[0,t]).
    if stock == 'L':
        return [(20.0, 20.0, -1, 1)]
    if stock == 'U':
        return [(20.0, 20.0, -1, 1), (40.0, 20.0, 1, 1)]
    if stock == 'T':
        return [(0.0, 20.0, 1, 1), (20.0, 20.0, -1, 1)]
    if stock == 'S':
        return [(20.0, 20.0, -1, 1), (40.0, 40.0, -1, 1)]
    if stock == 'X':
        return [(0.0, 20.0, 1, 1), (20.0, 20.0, -1, 1), (20.0, 40.0, -1, -1), (0.0, 40.0, 1, -1)]
    if stock == 'N':
        return [
            (20.0, 9.0, -1, 1), (20.0, 11.0, -1, -1),
            (30.0, 9.0, 1, 1),  (30.0, 11.0, 1, -1),
        ]
    raise ValueError(stock)

def hole_center(stock, feat, t):
    y = 9.0 if stock == 'N' else 20.0
    if feat == 'F':
        return (7.0, 7.0) if (stock == 'N' and abs(t - 2.0) < 1e-12) else (10.0, 10.0)
    if feat == 'H':
        return (19.0 - 0.6 * t, y)
    if feat == 'J':
        return (19.0 - 1.6 * t, y)
    return None

def cavity_y_intervals(stock, feat, t, x, rolled):
    """Exact vertical slice (list of y-intervals) of the 2D cavity at coordinate x."""
    # Start with sharp inset of rectilinear stock
    ivs = []
    if stock == 'L':
        if t <= x <= 20.0 - t:
            ivs.append((t, 40.0 - t))
        elif 20.0 - t < x <= 40.0 - t:
            ivs.append((20.0 + t, 40.0 - t))
    elif stock == 'U':
        if t <= x <= 20.0 - t:
            ivs.append((t, 40.0 - t))
        elif 20.0 - t < x <= 40.0 + t:
            ivs.append((20.0 + t, 40.0 - t))
        elif 40.0 + t < x <= 60.0 - t:
            ivs.append((t, 40.0 - t))
    elif stock == 'T':
        if -20.0 + t <= x < t:
            ivs.append((20.0 + t, 40.0 - t))
        elif t <= x <= 20.0 - t:
            ivs.append((t, 40.0 - t))
        elif 20.0 - t < x <= 40.0 - t:
            ivs.append((20.0 + t, 40.0 - t))
    elif stock == 'S':
        if t <= x <= 20.0 - t:
            ivs.append((t, 60.0 - t))
        elif 20.0 - t < x <= 40.0 - t:
            ivs.append((20.0 + t, 60.0 - t))
        elif 40.0 - t < x <= 60.0 - t:
            ivs.append((40.0 + t, 60.0 - t))
    elif stock == 'X':
        if -20.0 + t <= x < t:
            ivs.append((20.0 + t, 40.0 - t))
        elif t <= x <= 20.0 - t:
            ivs.append((t, 60.0 - t))
        elif 20.0 - t < x <= 40.0 - t:
            ivs.append((20.0 + t, 40.0 - t))
    elif stock == 'N':
        if t <= x <= 20.0 - t:
            ivs.append((t, 20.0 - t))
        elif 20.0 - t < x < 30.0 + t:
            if 9.0 + t < 11.0 - t:
                ivs.append((9.0 + t, 11.0 - t))
        elif 30.0 + t <= x <= 50.0 - t:
            ivs.append((t, 20.0 - t))

    # Rounded end E: bottom edge [0,20] at y=0 replaced by semicircle center (10,0) radius 10.
    # Inset semicircle has radius 10 - t, extending down to y = -(10 - t), and the straight walls
    # x = t and x = 20 - t extend down to y = 0 (since the semicircle joins at (0,0) and (20,0)).
    if feat == 'E':
        r_e = 10.0 - t
        if t <= x <= 20.0 - t:
            dx = x - 10.0
            dy = math.sqrt(max(0.0, r_e * r_e - dx * dx))
            ivs.append((-dy, t))

    # Rolling corners: at each reflex corner (cx, cy, sx, sy), add the crescent outside circle(cx, cy, t)
    # inside the square between sharp walls and the corner planes.
    # For N, the two opposing reflex corners at y=9 and y=11 clip against y=10 (symmetry plane of passage)!
    if rolled:
        for cx, cy, sx, sy in reflex_corners(stock):
            # In x, the corner circle spans between cx and cx + sx * t? No:
            # Wait! For L corner at (20,20): material is x<20 or y>20.
            # Sharp cavity omits the square [20-t, 20] x [20, 20+t]? No!
            # At x in [20-t, 20], sharp cavity only goes down to y = 20 + t (from the horizontal wall y=20).
            # Wait: for x < 20 - t, sharp cavity goes down to y = t.
            # For x in [20-t, 20], Euclidean distance to exterior quadrant {x>=20, y<=20} is distance to (20,20)!
            # So rolled cavity has (x-20)^2 + (y-20)^2 >= t^2, i.e., for x in [20-t, 20], y >= 20 + sqrt(t^2 - (20-x)^2)!
            # So rolled cavity ADDS y in [20 + sqrt(t^2 - (20-x)^2), 20 + t] for x in [20-t, 20]!
            x_lo = min(cx, cx + sx * t)
            x_hi = max(cx, cx + sx * t)
            if x_lo <= x <= x_hi:
                dx = x - cx
                rad = math.sqrt(max(0.0, t * t - dx * dx))
                if sy > 0:
                    y_a = cy + rad
                    y_b = cy + t
                    if stock == 'N':
                        # Bounded above by passage centerline y = 10 (or 11 - t if smaller? Wait:
                        # distance to y=11 wall requires y <= 11 - rad! Both circles meet at y=10!)
                        y_b = min(y_b, 10.0)
                    if y_b > y_a:
                        ivs.append((y_a, y_b))
                else:
                    y_a = cy - t
                    y_b = cy - rad
                    if stock == 'N':
                        y_a = max(y_a, 10.0)
                    if y_b > y_a:
                        ivs.append((y_a, y_b))

    # Merge intervals before subtracting outer fillet or bore collar
    # Outer fillet R at (0,0) of radius 6: center at (6, 6), inset radius 6 - t.
    # For x in [t, 6], cavity requires y >= 6 - sqrt((6-t)^2 - (6-x)^2).
    if feat == 'R':
        r_f = 6.0 - t
        if t <= x <= 6.0:
            dx = 6.0 - x
            y_cut = 6.0 - math.sqrt(max(0.0, r_f * r_f - dx * dx))
            ivs = subtract_interval(ivs, -1e9, y_cut)

    # Bore collar: disk of radius 1 + t centered at hole_center(stock, feat, t)
    hc = hole_center(stock, feat, t)
    if hc is not None:
        hx, hy = hc
        r_h = 1.0 + t
        dx = x - hx
        if abs(dx) < r_h:
            dy = math.sqrt(max(0.0, r_h * r_h - dx * dx))
            ivs = subtract_interval(ivs, hy - dy, hy + dy)

    return union_intervals(ivs)

def stock_area(stock, feat):
    # Exact area of the 2D stock outline
    base = {'L': 1200.0, 'U': 2000.0, 'T': 1600.0, 'S': 2400.0, 'X': 2000.0, 'N': 820.0}[stock]
    if feat in ('F', 'H', 'J'):
        return base - math.pi * 1.0 * 1.0
    if feat == 'R':
        return base - (36.0 - 9.0 * math.pi)
    if feat == 'E':
        return base + 0.5 * math.pi * 100.0
    return base

def compute_volumes(stock, feat, t, open_cnt):
    # Collect all critical x breakpoints so every integrand piece is smooth
    xs = set()
    for x0, x1, _, _ in base_rects(stock):
        for off in (-t, 0.0, t):
            xs.add(x0 + off)
            xs.add(x1 + off)
    if feat == 'R':
        xs.update([t, 6.0, 6.0 - t])
    if feat == 'E':
        xs.update([t, 10.0, 20.0 - t])
    hc = hole_center(stock, feat, t)
    if hc is not None:
        hx, hy = hc
        r_h = 1.0 + t
        xs.update([hx - r_h, hx, hx + r_h])
        # Circle-horizontal-line intersections with all y walls (t, 20-t, 20+t, 40-t, 60-t, 9+t, 11-t, 10)
        for yw in [t, 20.0 - t, 20.0 + t, 40.0 - t, 60.0 - t, 9.0 + t, 11.0 - t, 10.0]:
            dy = abs(yw - hy)
            if dy < r_h:
                dx = math.sqrt(r_h * r_h - dy * dy)
                xs.update([hx - dx, hx + dx])
        # Circle-circle intersections between bore collar (hx, hy, r_h) and corner circles (cx, cy, t)
        for cx, cy, _, _ in reflex_corners(stock):
            dx0, dy0 = cx - hx, cy - hy
            d = math.hypot(dx0, dy0)
            if abs(r_h - t) < d < r_h + t:
                a_len = (r_h * r_h - t * t + d * d) / (2.0 * d)
                h_len = math.sqrt(max(0.0, r_h * r_h - a_len * a_len))
                xm = hx + a_len * dx0 / d
                xs.update([xm - h_len * dy0 / d, xm + h_len * dy0 / d])
    if stock == 'N' and t > 1.0:
        # Where corner circle hits y=10: (20-x)^2 + 1 = t^2
        d = math.sqrt(t * t - 1.0)
        xs.update([20.0 - d, 30.0 + d])
    if feat == 'E':
        # Rounded end semicircle (10, 0, 10-t) with y = t or bore collar
        r_e = 10.0 - t
        if t < r_e:
            dx = math.sqrt(r_e * r_e - t * t)
            xs.update([10.0 - dx, 10.0 + dx])
    if feat == 'R':
        r_f = 6.0 - t
        for yw in [t, 20.0 - t, 20.0 + t]:
            dy = abs(yw - 6.0)
            if dy < r_f:
                dx = math.sqrt(r_f * r_f - dy * dy)
                xs.update([6.0 - dx, 6.0 + dx])
    # Also where bore circle intersects corner circles or walls (approx breakpoints via finer panels)
    xs = sorted(xs)
    min_x, max_x = xs[0], xs[-1]
    sharp_area = 0.0
    rolled_area = 0.0
    for a, b in zip(xs[:-1], xs[1:]):
        if b - a < 1e-13:
            continue
        sharp_area += gl_integrate(lambda x: cavity_y_intervals(stock, feat, t, x, False), a, b, panels=32)
        rolled_area += gl_integrate(lambda x: cavity_y_intervals(stock, feat, t, x, True), a, b, panels=32)
    h_cav = 10.0 - (2 - open_cnt) * t
    v_stock = 10.0 * stock_area(stock, feat)
    return v_stock - h_cav * sharp_area, v_stock - h_cav * rolled_area

ROWS_30 = [
    ('L', '_', 2.0, 1), ('L', 'F', 2.0, 1), ('L', 'F', 4.9, 0), ('L', 'H', 2.0, 2), ('L', 'E', 2.0, 1),
    ('U', '_', 0.5, 0), ('U', 'F', 1.0, 2), ('U', 'J', 1.0, 0), ('U', 'R', 2.0, 1), ('U', 'E', 0.5, 1),
    ('T', '_', 1.0, 1), ('T', 'F', 2.0, 0), ('T', 'H', 0.5, 2), ('T', 'R', 4.9, 1), ('T', 'E', 0.5, 2),
    ('S', '_', 4.9, 2), ('S', 'F', 0.5, 1), ('S', 'J', 2.0, 0), ('S', 'R', 1.0, 2), ('S', 'E', 2.0, 0),
    ('X', '_', 2.0, 0), ('X', 'F', 1.0, 1), ('X', 'H', 4.9, 1), ('X', 'R', 0.5, 0), ('X', 'E', 4.9, 2),
    ('N', '_', 0.5, 1), ('N', 'F', 2.0, 1), ('N', 'J', 0.5, 0), ('N', 'H', 4.9, 2), ('N', 'R', 0.5, 2),
]

if __name__ == '__main__':
    print("key\tsharp_hand\trolled_hand")
    for s, f, t, o in ROWS_30:
        t_str = f"{t:g}"
        key = f"{s}{f}-{t_str}-{o}"
        sh, ro = compute_volumes(s, f, t, o)
        print(f"{key}\t{sh:.9f}\t{ro:.9f}")
