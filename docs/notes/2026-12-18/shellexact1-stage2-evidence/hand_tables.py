from math import hypot, pi, sqrt

def rect_loft_shell(w0, d0, w1, d1, h, t, open_top=True):
    x0, x1 = w0/2, w1/2
    z0, z1 = d0/2, d1/2
    a = (x1 - x0) / h
    b = (z1 - z0) / h
    sa = hypot(1.0, a)
    sb = hypot(1.0, b)
    def vol_and_my(xo, zo, y1, y2):
        # integral of 4*(xo + a*y)*(zo + b*y) dy and * y dy
        v = 4.0 * (xo*zo*(y2-y1) + 0.5*(xo*b + zo*a)*(y2**2 - y1**2) + (a*b/3.0)*(y2**3 - y1**3))
        my = 4.0 * (0.5*xo*zo*(y2**2 - y1**2) + ((xo*b + zo*a)/3.0)*(y2**3 - y1**3) + (a*b/4.0)*(y2**4 - y1**4))
        return v, my
    v_out, my_out = vol_and_my(x0, z0, 0.0, h)
    xi0, zi0 = x0 - t*sa, z0 - t*sb
    y_hi = h if open_top else h - t
    v_in, my_in = vol_and_my(xi0, zi0, t, y_hi)
    v = v_out - v_in
    cy = (my_out - my_in) / v

    area_x = lambda zo, y1, y2: 2.0 * sa * (zo*(y2-y1) + 0.5*b*(y2**2 - y1**2))
    area_z = lambda xo, y1, y2: 2.0 * sb * (xo*(y2-y1) + 0.5*a*(y2**2 - y1**2))
    a_out = 2*area_x(z0, 0, h) + 2*area_z(x0, 0, h) + 4*x0*z0
    a_in = 2*area_x(zi0, t, y_hi) + 2*area_z(xi0, t, y_hi) + 4*(xi0 + a*t)*(zi0 + b*t)
    if open_top:
        a_top = 4*x1*z1 - 4*(xi0 + a*h)*(zi0 + b*h)
    else:
        a_top = 4*x1*z1 + 4*(xi0 + a*(h-t))*(zi0 + b*(h-t))
    return v, a_out + a_in + a_top, cy

def round_frustum_shell(r0, r1, h, t):
    slope = (r1 - r0) / h
    sc = hypot(1.0, slope)
    def vm(ro, y1, y2):
        # pi * integral (ro + slope*y)^2 dy and * y dy
        v = pi * (ro**2*(y2-y1) + ro*slope*(y2**2-y1**2) + (slope**2/3.0)*(y2**3-y1**3))
        my = pi * (0.5*ro**2*(y2**2-y1**2) + (2*ro*slope/3.0)*(y2**3-y1**3) + (slope**2/4.0)*(y2**4-y1**4))
        return v, my
    v_out, my_out = vm(r0, 0.0, h)
    ri0 = r0 - t*sc
    v_in, my_in = vm(ri0, t, h)
    v = v_out - v_in
    cy = (my_out - my_in) / v
    # lateral area = pi * sc * (r_lo + r_hi) * dy
    a_out = pi * sc * (r0 + r1) * h + pi * r0**2
    ri_bot = ri0 + slope*t
    ri_top = ri0 + slope*h
    a_in = pi * sc * (ri_bot + ri_top) * (h - t) + pi * ri_bot**2
    a_rim = pi * (r1**2 - ri_top**2)
    return v, a_out + a_in + a_rim, cy

cases = [
    ("flat-1x-t2-open1",     rect_loft_shell(16, 8, 30, 15, 40, 2, True)),
    ("flat-2x-t4-open1",     rect_loft_shell(32, 16, 60, 30, 80, 4, True)),
    ("flat-5x-t20-open1",    rect_loft_shell(80, 40, 150, 75, 200, 20, True)),
    ("flat-2x-t1-open1",     rect_loft_shell(32, 16, 60, 30, 80, 1, True)),
    ("flat-2x-t4-closed",    rect_loft_shell(32, 16, 60, 30, 80, 4, False)),
    ("flat-steep-t3-open1",  rect_loft_shell(20, 10, 80, 20, 60, 3, True)),
    ("flat-square-t4-open1", rect_loft_shell(32, 32, 60, 60, 80, 4, True)),
    ("flat-const-t4-open1",  rect_loft_shell(32, 16, 32, 16, 80, 4, True)),
    ("round-taper-t4-open1", round_frustum_shell(16, 30, 80, 4)),
]
for name, (v, a, cy) in cases:
    print(f"{name:22s}  V={v:.15f}  A={a:.15f}  Cy={cy:.15f}")

# Cut across +Z wall of Double (32x16 -> 60x30, H=80):
# Box x in [-10,10], y in [20,60], z in [5,25].
# +Z wall is z(y) = 8 + 0.0875*y; on y in [20,60]: z(20)=9.75, z(60)=13.25.
# Removed prism: width=20, height=40, z_depth(y) = 3 + 0.0875*y -> avg 6.5 -> V_cut = 5200.
# Area change:
#   - removed from +Z wall: 20 * 40 * sqrt(1 + 0.0875^2)
#   + added back wall at z=5: 20 * 40 = 800
#   + added two side walls at x=+-10: 2 * (40 * 6.5) = 520
#   + added bottom wall at y=20: 20 * (9.75 - 5) = 95
#   + added top wall at y=60: 20 * (13.25 - 5) = 165
v_loft, a_loft, _ = rect_loft_shell(32, 16, 60, 30, 80, 0.0, False)
# Wait: for bare loft, compute directly:
a, b = 14/80, 7/80
sa, sb = hypot(1, a), hypot(1, b)
v_bare = 4 * (16*8*80 + 0.5*(16*b + 8*a)*80**2 + (a*b/3)*80**3)
a_bare = 32*16 + 60*30 + 2*2*sa*(8*80 + 0.5*b*80**2) + 2*2*sb*(16*80 + 0.5*a*80**2)
v_cut = v_bare - 5200.0
a_cut = a_bare - 800.0*sb + 800.0 + 520.0 + 95.0 + 165.0
# Centroid of cut:
my_bare = 4 * (0.5*16*8*80**2 + ((16*b + 8*a)/3)*80**3 + (a*b/4)*80**4)
# Removed prism moments: x in [-10,10], y in [20,60], z in [5, 8+b*y]
# my_rem = 20 * integral_{20}^{60} y * (3 + b*y) dy
my_rem = 20 * (1.5*(60**2 - 20**2) + (b/3)*(60**3 - 20**3))
# mz_rem = 20 * integral_{20}^{60} 0.5 * ((8+b*y)^2 - 5^2) dy
#        = 10 * integral_{20}^{60} (39 + 16*b*y + b^2*y^2) dy
mz_rem = 10 * (39*(60-20) + 8*b*(60**2-20**2) + (b**2/3)*(60**3-20**3))
cy_cut = (my_bare - my_rem) / v_cut
cz_cut = (0.0 - mz_rem) / v_cut
print(f"{'double-cut-wall':22s}  V={v_cut:.15f}  A={a_cut:.15f}  Cy={cy_cut:.15f}  Cz={cz_cut:.15f}")
