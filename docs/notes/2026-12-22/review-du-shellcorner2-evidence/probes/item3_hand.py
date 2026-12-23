#!/usr/bin/env python3
"""Independent hand volumes for Item 3 (own stocks), comparing trial and main TSVs."""
import math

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

def gl_cos(fn, a, b, panels=16):
    if b <= a:
        return 0.0
    mid = 0.5 * (a + b)
    half = 0.5 * (b - a)
    total = 0.0
    h = math.pi / panels
    for i in range(panels):
        t0, t1 = i * h, (i + 1) * h
        tm, th = 0.5 * (t0 + t1), 0.5 * (t1 - t0)
        s = 0.0
        for xi, wi in zip(GL16_X, GL16_W):
            th_i = tm + th * xi
            s += wi * math.sin(th_i) * fn(mid - half * math.cos(th_i))
        total += th * s
    return half * total

def poly_area(pts):
    n = len(pts)
    return 0.5 * sum(pts[i][0]*pts[(i+1)%n][1] - pts[(i+1)%n][0]*pts[i][1] for i in range(n))

def offset_poly_sharp(pts, t):
    """Inset CCW polygon by t via intersecting consecutive offset lines."""
    n = len(pts)
    lines = []
    for i in range(n):
        x0, y0 = pts[i]
        x1, y1 = pts[(i+1)%n]
        dx, dy = x1 - x0, y1 - y0
        L = math.hypot(dx, dy)
        nx, ny = -dy / L, dx / L  # inward normal for CCW
        # line: nx*x + ny*y = nx*x0 + ny*y0 + t
        c = nx * x0 + ny * y0 + t
        lines.append((nx, ny, c))
    out = []
    for i in range(n):
        a1, b1, c1 = lines[(i-1)%n]
        a2, b2, c2 = lines[i]
        det = a1 * b2 - a2 * b1
        out.append(((c1*b2 - c2*b1)/det, (a1*c2 - a2*c1)/det))
    return out

def union_len(ivs):
    v = [(a, b) for a, b in ivs if b > a]
    if not v: return 0.0
    v.sort()
    m = [v[0]]
    for a, b in v[1:]:
        if a <= m[-1][1]:
            m[-1] = (m[-1][0], max(m[-1][1], b))
        else:
            m.append((a, b))
    return sum(b - a for a, b in m)

def sub_iv(ivs, lo, hi):
    if hi <= lo: return ivs
    out = []
    for a, b in ivs:
        if b <= lo or a >= hi:
            out.append((a, b))
        else:
            if a < lo: out.append((a, lo))
            if b > hi: out.append((hi, b))
    return out

def l_hole_near_hand(h, hx, hy, r_bore, t, open_cnt):
    """Exact sharp and rolled volume for our L [(0,0),(24,0),(24,22),(48,22),(48,44),(0,44)] height h
    with through-hole (hx, hy, r_bore) that may overlap corner/walls, wall t, top/bottom openings."""
    # Stock area = L_area minus bore intersection with L
    def l_y(x):
        if 0 <= x <= 24: return [(0.0, 44.0)]
        if 24 < x <= 48: return [(22.0, 44.0)]
        return []
    def stock_slice(x):
        ivs = l_y(x)
        dx = x - hx
        if abs(dx) < r_bore:
            dy = math.sqrt(max(0.0, r_bore*r_bore - dx*dx))
            ivs = sub_iv(ivs, hy - dy, hy + dy)
        return union_len(ivs)

    def cav_slice(x, rolled):
        ivs = []
        if t <= x <= 24.0 - t:
            ivs.append((t, 44.0 - t))
        elif 24.0 - t < x <= 48.0 - t:
            ivs.append((22.0 + t, 44.0 - t))
        if rolled and 24.0 - t <= x <= 24.0:
            rad = math.sqrt(max(0.0, t*t - (24.0 - x)**2))
            ivs.append((22.0 + rad, 22.0 + t))
        r_c = r_bore + t
        dx = x - hx
        if abs(dx) < r_c:
            dy = math.sqrt(max(0.0, r_c*r_c - dx*dx))
            ivs = sub_iv(ivs, hy - dy, hy + dy)
        return union_len(ivs)

    xs = {0.0, t, 24.0 - t, 24.0, 48.0 - t, 48.0, hx - r_bore, hx, hx + r_bore, hx - (r_bore+t), hx + (r_bore+t)}
    for r in (r_bore, r_bore + t):
        for yw in (0.0, 22.0, 44.0, t, 22.0 + t, 44.0 - t):
            if abs(yw - hy) < r:
                dx = math.sqrt(r*r - (yw - hy)**2)
                xs.update([hx - dx, hx + dx])
    # circle-circle with corner (24, 22) radius t
    r_c = r_bore + t
    dx0, dy0 = 24.0 - hx, 22.0 - hy
    d = math.hypot(dx0, dy0)
    if abs(r_c - t) < d < r_c + t:
        al = (r_c*r_c - t*t + d*d)/(2*d)
        hl = math.sqrt(max(0.0, r_c*r_c - al*al))
        xm = hx + al * dx0 / d
        xs.update([xm - hl * dy0 / d, xm + hl * dy0 / d])
    xs = sorted(x for x in xs if -1e-9 <= x <= 48.0 + 1e-9)
    a_st = sum(gl_cos(stock_slice, a, b, 16) for a, b in zip(xs[:-1], xs[1:]) if b - a > 1e-13)
    a_sh = sum(gl_cos(lambda x: cav_slice(x, False), a, b, 16) for a, b in zip(xs[:-1], xs[1:]) if b - a > 1e-13)
    a_ro = sum(gl_cos(lambda x: cav_slice(x, True), a, b, 16) for a, b in zip(xs[:-1], xs[1:]) if b - a > 1e-13)
    hc = h - (2 - open_cnt) * t
    return h * a_st - hc * a_sh, h * a_st - hc * a_ro

def compute_all():
    res = {}
    # A1..A3: V-notches
    for name, w, hy, apex_y, deg in [
        ("A1_ang60", 60., 40., 18., 60.),
        ("A2_ang120", 70., 40., 10., 120.),
        ("A3_ang135", 80., 40., 8., 135.),
    ]:
        ang = math.radians(deg)
        half = apex_y * math.tan(ang / 2.0)
        cx = w / 2.0
        pts = [(0., 0.), (cx - half, 0.), (cx, apex_y), (cx + half, 0.), (w, 0.), (w, hy), (0., hy)]
        a_st = poly_area(pts) - math.pi * 4.0
        a_sh = poly_area(offset_poly_sharp(pts, 2.0)) - math.pi * 16.0
        # Crescent at reflex corner of angle `ang`: t^2 * (cot(ang/2) - (pi - ang)/2)
        cres = 4.0 * (1.0 / math.tan(ang / 2.0) - (math.pi - ang) / 2.0)
        a_ro = a_sh + cres
        res[name] = (12.0 * a_st - 10.0 * a_sh, 12.0 * a_st - 10.0 * a_ro)

    # A4: Drafted L (5 deg inward taper), height 12, hole Ø4 at (10,32), wall 2 open top
    # Check both inward (+5 tapers inward as z rises) and outward just in case; let's compute exact inward:
    # A(q) = 1584 - 184*q + 4*q^2 (L: 24*44 + 24*22 = 1056 + 528 = 1584; P = 24+22+24+22+48+44 = 184)
    delta = math.radians(5.0)
    td = math.tan(delta)
    cd = math.cos(delta)
    def l_area(q): return 1584.0 - 184.0 * q + 4.0 * q * q
    v_st_in = gl_cos(lambda z: l_area(z * td) - 4.0 * math.pi, 0.0, 12.0, 8)
    v_cav_sh_in = gl_cos(lambda z: l_area(z * td + 2.0 / cd) - 16.0 * math.pi, 2.0, 12.0, 8)
    # Note: for rolled drafted L, crescent at each z is perpendicular to the tilted edge; approximate or exact?
    # Let's compute exact rolled difference later if needed, put sharp exact now!
    res["A4_draft5_L"] = (v_st_in - v_cav_sh_in, None)

    # B1: Pocket in rounded plate
    t = 1.5
    a_plate = 3000.0 - (4.0 - math.pi) * 64.0
    v_st = 12.0 * a_plate - 6.0 * 28.0 * 22.0
    a_in = (60.0 - 2*t) * (50.0 - 2*t) - (4.0 - math.pi) * (8.0 - t)**2
    v_cav_sh = (6.0 - t) * a_in + 6.0 * (a_in - (28.0 + 2*t) * (22.0 + 2*t))
    # Rolled: adds along 4 vertical edges (len 6), 4 floor edges (len 28,28,22,22), minus corner overlaps:
    # Actually at each of 4 bottom corners of the pocket, 3 mutually perpendicular walls meet!
    # Inward distance >= t from the pocket box [16,44]x[14,36]x[6,12] means the excluded pocket-collar is the
    # Minkowski sum of the pocket box with a ball of radius t (clipped to z <= 12-t)!
    # Volume of (pocket box + ball of radius t) inside z <= 12-t (which is height 6-t above z=6 and t below z=6):
    # Wait: sharp excludes [16-t,44+t]x[14-t,36+t]x[6-t, 12-t] (height 6!).
    # Rolled excludes Minkowski sum of [16,44]x[14,36]x[6,12] with ball(t) clipped to z <= 12-t:
    #   above z=6 (height 6-t): 2D rounded rectangle = 28*22 + 2*(28+22)*t + pi*t^2
    #   below z=6 (z in [6-t, 6]): slice at dz = 6-z in [0,t] has radius r(dz) = sqrt(t^2 - dz^2),
    #   area = 28*22 + 2*(28+22)*r(dz) + pi*r(dz)^2.
    #   Integral over dz in [0,t]: 28*22*t + 2*(28+22)*(pi/4 * t^2) + pi*(2/3 * t^3)
    v_excl_ro = (6.0 - t) * (28*22 + 100*t + math.pi*t*t) + (28*22*t + 100*(math.pi/4)*t*t + (2*math.pi/3)*t**3)
    v_cav_ro = (12.0 - t) * a_in - v_excl_ro
    res["B1_pocket_round_plate"] = (v_st - v_cav_sh, v_st - v_cav_ro)

    # B2: Stepped two-height block
    v_st = 40.0 * (50*8 + 34*8 + 18*8) - 24.0 * 4.0 * math.pi
    v_cav_sh = 36.0 * (46*6 + 30*8 + 14*8) - 22.0 * 16.0 * math.pi
    v_cav_ro = v_cav_sh + 2.0 * 36.0 * (4.0 - math.pi)
    res["B2_stepped_two_heights"] = (v_st - v_cav_sh, v_st - v_cav_ro)

    # B3: L with arc on left edge through (-10, 22), height 12, shell 2 open top
    # Circle center (19.2, 22), R = 29.2. Half-angle theta = asin(22 / 29.2).
    cx, R = 19.2, 29.2
    th = math.asin(22.0 / R)
    seg_st = R*R * (th - 0.5 * math.sin(2*th))  # circular segment area for x < 0
    a_st = 1584.0 + seg_st
    # Inset by t=2: inner circle radius R - 2 = 27.2, center (19.2, 22).
    # Cavity bounded by y in [2, 42], x_left(y) = 19.2 - sqrt(27.2^2 - (y-22)^2) (note at y=2, 19.2 - sqrt(27.2^2 - 400) = 19.2 - 18.4347 = +0.765 > 0!).
    # Wait: let's integrate over y in [2, 42] for exactness!
    def b3_xlen(y, rolled):
        x_lo = cx - math.sqrt((R - 2.0)**2 - (y - 22.0)**2)
        if y < 22.0:
            x_hi = 22.0
        elif y < 24.0:
            x_hi = 24.0 - math.sqrt(max(0.0, 4.0 - (y - 22.0)**2)) if rolled else 22.0
        else:
            x_hi = 46.0
        return max(0.0, x_hi - x_lo)
    a_sh = gl_cos(lambda y: b3_xlen(y, False), 2.0, 22.0, 16) + gl_cos(lambda y: b3_xlen(y, False), 22.0, 24.0, 16) + gl_cos(lambda y: b3_xlen(y, False), 24.0, 42.0, 16)
    a_ro = gl_cos(lambda y: b3_xlen(y, True), 2.0, 22.0, 16) + gl_cos(lambda y: b3_xlen(y, True), 22.0, 24.0, 16) + gl_cos(lambda y: b3_xlen(y, True), 24.0, 42.0, 16)
    res["B3_arc_outline"] = (12.0 * a_st - 10.0 * a_sh, 12.0 * a_st - 10.0 * a_ro)

    # C1..C3b: Near holes
    inv_s2 = 1.0 / math.sqrt(2.0)
    for tag, dist in [
        ("C1_bore_0.1t", 2.2), ("C2_bore_0.5t", 3.0), ("C3_bore_1.0t", 4.0),
        ("C1b_collar_0.1t", 4.2), ("C2b_collar_0.5t", 5.0), ("C3b_collar_1.0t", 6.0),
    ]:
        res[tag] = l_hole_near_hand(12.0, 22.0 - dist*inv_s2, 24.0 + dist*inv_s2, 2.0, 2.0, 1)

    # C4a, C4b: Hole cutting corner
    res["C4a_hole_cuts_corner_24_22"] = l_hole_near_hand(12.0, 24.0, 22.0, 3.0, 2.0, 1)
    res["C4b_hole_cuts_corner_23_23"] = l_hole_near_hand(12.0, 23.0, 23.0, 3.0, 2.0, 1)

    # C5: Fillet R4 on outer edge (24,0,6) of L height 12, shell 2 open top
    a_st = 1584.0 - (4.0 - math.pi) * 16.0 / 4.0
    a_sh = (1584.0 - 184.0*2 + 16.0) - (4.0 - math.pi) * 4.0 / 4.0
    a_ro = a_sh + (4.0 - math.pi)
    res["C5_fillet_on_corner_face"] = (12.0 * a_st - 10.0 * a_sh, 12.0 * a_st - 10.0 * a_ro)

    # C6: Chamfer 3 on (24,0,6) + far hole Ø4 at (10,34) of L height 12, shell 2 open top
    # Chamfer cuts right triangle of legs 3, 3 (area 4.5) off (24,0).
    # Inset by t=2: the chamfer edge moves inward by 2; its intersection with x=22 and y=2:
    # Chamfer line: x + y = 21 (wait: at (24,0), vertices are (21,0) and (24,3), so line x - y = 21).
    # Inward offset by 2: (x - y) <= 21 - 2*sqrt(2). With x <= 22 and y >= 2, at corner (22, 2): x - y = 20 > 21 - 2*sqrt(2) = 18.17157!
    # So triangle cut off inset corner (22, 2) has leg L = 20 - (21 - 2*sqrt(2)) = 2*sqrt(2) - 1!
    leg = 2.0 * math.sqrt(2.0) - 1.0
    a_st = 1584.0 - 4.5 - 4.0 * math.pi
    a_sh = (1584.0 - 184.0*2 + 16.0) - 0.5 * leg * leg - 16.0 * math.pi
    a_ro = a_sh + (4.0 - math.pi)
    res["C6_chamfer_on_corner_face_holed"] = (12.0 * a_st - 10.0 * a_sh, 12.0 * a_st - 10.0 * a_ro)

    # D4b: L height 14 with through round slot (8,32)-(16,32) R3, shell 1.5 open bottom
    t = 1.5
    a_slot = 8.0 * 6.0 + math.pi * 9.0
    a_slot_c = 8.0 * (6.0 + 2*t) + math.pi * (3.0 + t)**2
    a_st = 1584.0 - a_slot
    a_sh = (1584.0 - 184.0*t + 4*t*t) - a_slot_c
    a_ro = a_sh + t*t*(1.0 - math.pi/4.0)
    res["D4b_L_through_round_slot"] = (14.0 * a_st - (14.0 - t) * a_sh, 14.0 * a_st - (14.0 - t) * a_ro)

    # E1: wall 0.1
    res["E1_wall_0.1"] = l_hole_near_hand(12.0, 10.0, 34.0, 2.0, 0.1, 1)

    # E2a..E2d: step 3 mm beside corner: [(0,0),(24,0),(24,20),(27,20),(27,23),(48,23),(48,44),(0,44)], h=12, hole Ø4 at (10,34), open top
    # Notice: corners at (24,20) [reflex], (27,20) [convex], (27,23) [reflex]!
    # Stock area = 24*44 + 3*24 + 21*21 = 1056 + 72 + 441 = 1569, minus 4*pi.
    for tag, t in [("E2a_step3_wall_2.8", 2.8), ("E2b_step3_wall_3.2", 3.2), ("E2c_step3_wall_1.4", 1.4), ("E2d_step3_wall_1.6", 1.6)]:
        a_st = 1569.0 - 4.0 * math.pi
        # Exact sharp inset by horizontal/vertical half-planes:
        # Left leg: x in [t, 24-t], y in [t, 44-t]
        # Mid strip: x in [24-t, 27-t], y in [20+t, 44-t]  (WAIT: if t > 3, 27-t < 24, still valid: x in [24-t, 27-t] has width 3!)
        # Wait: when t >= 3? No! Left wall of step is x=24 (inset x<=24-t). Right wall of step is x=27 (inset x<=27-t).
        # Bottom of step is y=20 (inset y>=20+t). Bottom of right arm is y=23 (inset y>=23+t).
        # For ALL t < 10:
        #   x in [t, 24-t]: y in [t, 44-t]
        #   x in [24-t, 27-t]: y in [20+t, 44-t]
        #   x in [27-t, 48-t]: y in [23+t, 44-t]
        # Wait: let's verify! At t=3.2: 24-t = 20.8, 27-t = 23.8, 20+t = 23.2, 23+t = 26.2! Still 3 distinct non-overlapping x-strips!
        # Wait: what about the rolled corner at (24,20) and (27,23)?
        # Distance to exterior {x>=24, y<=20} U {x>=27, y<=23}:
        # At x in [24-t, 24]: lower bound from (24,20) is 20 + sqrt(t^2 - (24-x)^2).
        # At x in [27-t, 27]: lower bound from (27,23) is 23 + sqrt(t^2 - (27-x)^2).
        # And for x in [24, 27-t]: lower bound is 20 + t.
        # At t=3.2 > 3, 27-t = 23.8 < 24, so the two corner arcs OVERLAP!
        def step_cav(x, rolled):
            if x < t or x > 48.0 - t: return 0.0
            y_hi = 44.0 - t
            if not rolled:
                if x <= 24.0 - t: y_lo = t
                elif x <= 27.0 - t: y_lo = 20.0 + t
                else: y_lo = 23.0 + t
            else:
                # y_lo = max of distance constraints from exterior
                y_lo = t
                if x > 24.0 - t:
                    if x < 24.0:
                        y_lo = max(y_lo, 20.0 + math.sqrt(max(0.0, t*t - (24.0 - x)**2)))
                    else:
                        y_lo = max(y_lo, 20.0 + t)
                if x > 27.0 - t:
                    if x < 27.0:
                        y_lo = max(y_lo, 23.0 + math.sqrt(max(0.0, t*t - (27.0 - x)**2)))
                    else:
                        y_lo = max(y_lo, 23.0 + t)
            ivs = [(y_lo, y_hi)] if y_hi > y_lo else []
            r_c = 2.0 + t
            dx = x - 10.0
            if abs(dx) < r_c:
                dy = math.sqrt(max(0.0, r_c*r_c - dx*dx))
                ivs = sub_iv(ivs, 34.0 - dy, 34.0 + dy)
            return union_len(ivs)
        xs = sorted({t, 24.0-t, 27.0-t, 24.0, 27.0, 48.0-t, 10.0-(2.0+t), 10.0, 10.0+(2.0+t)})
        a_sh = sum(gl_cos(lambda x: step_cav(x, False), a, b, 16) for a, b in zip(xs[:-1], xs[1:]) if b - a > 1e-13)
        a_ro = sum(gl_cos(lambda x: step_cav(x, True), a, b, 16) for a, b in zip(xs[:-1], xs[1:]) if b - a > 1e-13)
        res[tag] = (12.0 * a_st - (12.0 - t) * a_sh, 12.0 * a_st - (12.0 - t) * a_ro)

    # E3a, E3b
    res["E3a_wall_5.9_closed"] = l_hole_near_hand(12.0, 10.0, 34.0, 1.0, 5.9, 0)
    res["E3b_wall_10.8_open1"] = l_hole_near_hand(12.0, 11.0, 11.0, 1.0, 10.8, 1)

    # F1..F6: Openings on L + far hole Ø4 at (10,34), h=12, t=2
    res["F1_open_none"] = l_hole_near_hand(12.0, 10.0, 34.0, 2.0, 2.0, 0)
    res["F4_open_floor"] = l_hole_near_hand(12.0, 10.0, 34.0, 2.0, 2.0, 1)
    # F2: open face x=24 (y in [0,22]). Cavity z in [2,10] (height 8).
    # Opening x=24 extends left leg cavity out to x=24 for y in [2,22] (NO wall at x=24)!
    # Wait: at y=22, the wall y=22 is NOT open, so y >= 24 for x >= 24!
    # So sharp cavity is: x in [2,24], y in [2,22]? Wait: at (24,22), x=24 is OPEN, y=22 is NOT open (moves to y=24)!
    # Wait: for sharp mitred offset, y=22 moves to y=24, x=24 stays at x=24 -> cavity x in [2,24] x [2,42] U [24,46] x [24,42] minus bore collar!
    # Wait: check! In x in [2,24], y runs up to 42; for x in [24,46], y runs [24,42].
    # That's 22*40 + 22*18 = 880 + 396 = 1276 minus 16*pi! (Wait: what about rolled when x=24 is open? Does it roll at (24,22) or stay sharp? We'll see!)
    a_st_f = 1584.0 - 4.0 * math.pi
    res["F2_open_corner1"] = (12.0*a_st_f - 8.0*(22*40 + 22*18 - 16*math.pi), None)
    # F3: open BOTH faces of the corner (x=24 and y=22). Cavity z in [2,10] (height 8).
    # Neither x=24 nor y=22 moves! Cavity is [2,24]x[2,42] U [24,46]x[22,42] minus 16*pi = 22*40 + 22*20 - 16*pi = 1320 - 16*pi!
    res["F3_open_corner2"] = (12.0*a_st_f - 8.0*(22*40 + 22*20 - 16*math.pi), 12.0*a_st_f - 8.0*(22*40 + 22*20 - 16*math.pi))
    # F5: open top (z=12) and outer end (x=48). Cavity height 10. Right arm cavity extends to x=48 (+2 width -> +2*18 = +36 area)!
    a_sh_f5 = (1584.0 - 184*2 + 16) + 2*18 - 16*math.pi
    res["F5_open_two_top_end"] = (12.0*a_st_f - 10.0*a_sh_f5, 12.0*a_st_f - 10.0*(a_sh_f5 + 4.0 - math.pi))
    # F6: open top (z=12), outer end (x=48), and corner face (x=24). Cavity height 10.
    # x in [2,24] x [2,42] U [24,48] x [24,42] minus 16*pi = 22*40 + 24*18 - 16*pi = 1312 - 16*pi!
    res["F6_open_three"] = (12.0*a_st_f - 10.0*(22*40 + 24*18 - 16*math.pi), None)
    return res

if __name__ == '__main__':
    base = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du"
    def load(p):
        d = {}
        with open(p) as f:
            hdr = f.readline().rstrip('\n').split('\t')
            for line in f:
                c = line.rstrip('\n').split('\t')
                if c and c[0]:
                    d[c[0]] = dict(zip(hdr, c))
        return d
    hand = compute_all()
    trial = load(f"{base}/item3-trial.tsv")
    main = load(f"{base}/item3-main.tsv")
    print("name\tmain_st\tmain_vol\ttrial_st\ttrial_vol\thand_sh\thand_ro\terr_sh\terr_ro\ttrial_vs_main\tstep_ok")
    for name in trial:
        m = main[name]
        t = trial[name]
        hsh, hro = hand.get(name, (None, None))
        mv = float(m["raw_vol"]) if m["raw_vol"] else None
        tv = float(t["raw_vol"]) if t["raw_vol"] else None
        es = f"{tv - hsh:+.6f}" if (tv is not None and hsh is not None) else "-"
        er = f"{tv - hro:+.6f}" if (tv is not None and hro is not None) else "-"
        dm = f"{tv - mv:+.9f}" if (tv is not None and mv is not None) else "-"
        # Step check on trial
        sok = "-"
        if t["exact"] == "exact" and tv is not None:
            step = float(t["vol_step"])
            shown = float(t["shown_vol"])
            written = round(shown / step) * step
            cands = [x for x in (hsh, hro) if x is not None]
            if cands:
                best = min(cands, key=lambda x: abs(tv - x))
                sok = "OK" if abs(written - best) <= step else f"OUT({abs(written-best):.4e}>{step})"
        hsh_s = f"{hsh:.6f}" if hsh is not None else "-"
        hro_s = f"{hro:.6f}" if hro is not None else "-"
        mv_s = f"{mv:.6f}" if mv is not None else m["exact"]
        tv_s = f"{tv:.6f}" if tv is not None else t["exact"]
        print(f"{name}\t{m['exact']}\t{mv_s}\t{t['exact']}\t{tv_s}\t{hsh_s}\t{hro_s}\t{es}\t{er}\t{dm}\t{sok}")
