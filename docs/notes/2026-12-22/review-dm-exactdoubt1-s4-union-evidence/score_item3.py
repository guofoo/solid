import csv, math
from decimal import Decimal, getcontext
getcontext().prec = 50

def d_sqrt(x): return x.sqrt()

def d_atan(x):
    # High-precision atan(x) for |x| <= 1 using Taylor after argument reduction
    if x < 0: return -d_atan(-x)
    if x > Decimal(1):
        return d_pi() / 2 - d_atan(Decimal(1) / x)
    # Reduce by halving formula: atan(x) = 2*atan(x/(1+sqrt(1+x^2)))
    k = 0
    while x > Decimal("0.05"):
        x = x / (Decimal(1) + (Decimal(1) + x*x).sqrt())
        k += 1
    x2 = x * x
    term = x
    s = x
    n = 1
    while abs(term) > Decimal("1e-48"):
        term = -term * x2
        n += 2
        s += term / n
    return s * (Decimal(2) ** k)

def d_pi():
    # Machin's formula: pi/4 = 4*atan(1/5) - atan(1/239)
    def atan_inv(m):
        inv = Decimal(1) / Decimal(m)
        inv2 = inv * inv
        term = inv
        s = inv
        n = 1
        while abs(term) > Decimal("1e-48"):
            term = -term * inv2
            n += 2
            s += term / n
        return s
    return Decimal(4) * (Decimal(4) * atan_inv(5) - atan_inv(239))

def d_sin_cos(x):
    x2 = x * x
    # sin
    term = x
    s = x
    n = 1
    while abs(term) > Decimal("1e-48"):
        term = -term * x2 / Decimal((n+1)*(n+2))
        n += 2
        s += term
    # cos
    term = Decimal(1)
    c = Decimal(1)
    n = 0
    while abs(term) > Decimal("1e-48"):
        term = -term * x2 / Decimal((n+1)*(n+2))
        n += 2
        c += term
    return s, c

def d_acos(x):
    if x >= 1: return Decimal(0)
    if x <= -1: return d_pi()
    return d_pi() / 2 - d_atan(x / (Decimal(1) - x*x).sqrt())

# DM_LOFT parameters
W0, D0, W1, D1, X1, H, R = map(Decimal, ["20", "10", "36", "18", "4", "40", "2.5"])
x0 = W0 / 2
z0 = D0 / 2
ax = (X1 + W1/2 - x0) / H
axm = (X1 - W1/2 + x0) / H
bz = (D1/2 - z0) / H
dw = (W1 - W0) / H

# 1. Exact stock volume in 50-digit Decimal
# V_loft = H/6 * (W0*D0 + 4*((W0+W1)/2)*((D0+D1)/2) + W1*D1)
V_loft = H / Decimal(6) * (W0*D0 + Decimal(4) * ((W0+W1)/2) * ((D0+D1)/2) + W1*D1)

# Fillet removal integral: int_{phi=0}^{top_phi} w(y(phi)) * (z0 + bz*y(phi) - zc - R*sin(phi)) * R*sin(phi) dphi
zc = z0 + bz * R - R * (Decimal(1) + bz*bz).sqrt()
top_phi = d_atan(Decimal(1) / bz)

def simpson_dec(f, a, b, n):
    h = (b - a) / Decimal(n)
    s = f(a) + f(b)
    for i in range(1, n):
        s += (Decimal(4) if i % 2 == 1 else Decimal(2)) * f(a + h * Decimal(i))
    return s * h / Decimal(3)

def fillet_integrand(phi):
    sp, cp = d_sin_cos(phi)
    y = R * (Decimal(1) - cp)
    w = W0 + dw * y
    dz = (z0 + bz * y) - (zc + R * sp)
    return w * dz * R * sp

V_fillet_200 = simpson_dec(fillet_integrand, Decimal(0), top_phi, 400)
V_fillet_400 = simpson_dec(fillet_integrand, Decimal(0), top_phi, 800)
# Exact closed-form integral of fillet_integrand(phi) = w(y)*dz*R*sin(phi) on [0, top_phi]:
# Let a = W0 + dw*R, b = -dw*R  so w = a + b*cos(phi)
# Let c = z0 + bz*R - zc, d_c = -bz*R, e_s = -R  so dz = c + d_c*cos(phi) + e_s*sin(phi)
# Product w*dz*R*sin(phi) = R * (a*c*sin + (a*d_c+b*c)*sin*cos + b*d_c*sin*cos^2 + a*e_s*sin^2 + b*e_s*sin^2*cos)
# Antiderivatives from 0 to T:
#   int sin       = 1 - cos T
#   int sin cos   = sin^2 T / 2
#   int sin cos^2 = (1 - cos^3 T) / 3
#   int sin^2     = T/2 - sin T cos T / 2
#   int sin^2 cos = sin^3 T / 3
sT, cT = d_sin_cos(top_phi)
a_w = W0 + dw * R
b_w = -dw * R
c_z = z0 + bz * R - zc
d_z = -bz * R
e_z = -R
V_fillet_exact = R * (
    a_w * c_z * (Decimal(1) - cT)
    + (a_w * d_z + b_w * c_z) * (sT * sT / Decimal(2))
    + b_w * d_z * (Decimal(1) - cT**3) / Decimal(3)
    + a_w * e_z * (top_phi / Decimal(2) - sT * cT / Decimal(2))
    + b_w * e_z * (sT**3) / Decimal(3)
)
assert abs(V_fillet_exact - V_fillet_400) < Decimal("1e-10"), f"fillet exact vs simpson: {V_fillet_exact - V_fillet_400}"
V_stock = V_loft - V_fillet_exact
print(f"50-digit V_loft   = {V_loft}")
print(f"50-digit V_fillet = {V_fillet_exact:.30f} (simpson800 diff={V_fillet_exact - V_fillet_400:.3e})")
print(f"50-digit V_stock  = {V_stock:.30f}")

# 2. Vector helpers in Decimal for chamfer run reference
def vadd(a, b): return (a[0]+b[0], a[1]+b[1], a[2]+b[2])
def vsub(a, b): return (a[0]-b[0], a[1]-b[1], a[2]-b[2])
def vmul(a, s): return (a[0]*s, a[1]*s, a[2]*s)
def vdot(a, b): return a[0]*b[0] + a[1]*b[1] + a[2]*b[2]
def vcross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def vnorm(a): return vdot(a, a).sqrt()
def vunit(a): return vmul(a, Decimal(1) / vnorm(a))

n_x = vunit((Decimal(1), -ax, Decimal(0)))
n_z = vunit((Decimal(0), -bz, Decimal(1)))
n_bot = (Decimal(0), Decimal(-1), Decimal(0))

def section_dec(e, n1, n2, d):
    t1 = vunit(vcross(n1, e))
    if vdot(t1, n2) > 0: t1 = vmul(t1, Decimal(-1))
    t2 = vunit(vcross(n2, e))
    if vdot(t2, n1) > 0: t2 = vmul(t2, Decimal(-1))
    c_val = vdot(t1, t2)
    if c_val > 1: c_val = Decimal(1)
    if c_val < -1: c_val = Decimal(-1)
    sin_a = (Decimal(1) - c_val*c_val).sqrt()
    area = Decimal("0.5") * d * d * sin_a
    cent = vmul(vadd(t1, t2), d / Decimal(3))
    return area, cent

def run_removed_dec(d_str):
    d = Decimal(d_str)
    # Piece 0: lateral straight edge from top=(x0+ax*H, H, z0+bz*H) to tangent=arc(0)
    sp0, cp0 = d_sin_cos(top_phi)
    y_t = R * (Decimal(1) - cp0)
    tangent = (x0 + ax * y_t, y_t, zc + R * sp0)
    top = (x0 + ax * H, H, z0 + bz * H)
    # Piece 0 is straight!
    L0 = vnorm(vsub(tangent, top))
    e0 = vunit(vsub(tangent, top))
    A0, c0 = section_dec(e0, n_x, n_z, d)
    vol0 = L0 * A0
    # End 0 plane: top face m0 = (0, 1, 0)
    m0 = (Decimal(0), Decimal(1), Decimal(0))
    s0 = -vdot(c0, m0) / vdot(e0, m0)
    end0 = -A0 * s0

    # Piece 2: bottom straight edge from b0=(x0, 0, zc) to b1=(x0, 0, -z0)
    b0 = (x0, Decimal(0), zc)
    b1 = (x0, Decimal(0), -z0)
    L2 = vnorm(vsub(b1, b0))
    e2 = vunit(vsub(b1, b0))
    A2, c2 = section_dec(e2, n_x, n_bot, d)
    vol2 = L2 * A2
    # End 1 plane: -Z wall z = -z0 - bz*y -> outward normal proportional to (0, bz, 1) -> wait: z + bz*y = -z0, normal (0, -bz, -1) or (0, bz, 1)? Ratio -(c.m)/(e.m) is sign-invariant!
    m1 = (Decimal(0), bz, Decimal(1))
    s1 = -vdot(c2, m1) / vdot(e2, m1)
    end1 = A2 * s1

    # Piece 1: arc parameterized by phi from top_phi down to 0 (t in [0,1], phi = top_phi*(1-t))
    # p(phi) = (x0 + ax*R*(1-cos phi), R*(1-cos phi), zc + R*sin phi)
    # Exact analytic derivatives wrt phi:
    # dp/dphi = (ax*R*sin phi, R*sin phi, R*cos phi)
    # d2p/dphi2 = (ax*R*cos phi, R*cos phi, -R*sin phi)
    # As t increases, phi decreases: e = -dp/dphi / |dp/dphi|, speed_phi = |dp/dphi|
    def arc_integrand(phi):
        sp, cp = d_sin_cos(phi)
        dp = (ax * R * sp, R * sp, R * cp)
        d2p = (ax * R * cp, R * cp, -R * sp)
        spd = vnorm(dp)
        # Note: e goes from tangent to b0, which is -dp/dphi direction
        e = vmul(dp, Decimal(-1) / spd)
        # Curvature vector kappa = (d2p - (d2p.e)*e) / spd^2  (invariant to sign of parameterization!)
        kappa = vmul(vsub(d2p, vmul(e, vdot(d2p, e))), Decimal(1) / (spd * spd))
        n_other = (Decimal(0), -cp, sp)
        A, c = section_dec(e, n_x, n_other, d)
        return spd * A * (Decimal(1) - vdot(kappa, c))

    vol1_200 = simpson_dec(arc_integrand, Decimal(0), top_phi, 400)
    vol1_400 = simpson_dec(arc_integrand, Decimal(0), top_phi, 800)
    assert abs(vol1_200 - vol1_400) < Decimal("1e-10"), f"arc quad diff: {vol1_200 - vol1_400}"
    return vol0 + vol1_400 + vol2 + end0 + end1, vol2 + end1

rem_16, _ = run_removed_dec("1.6")
rem_245, _ = run_removed_dec("2.45")
_, plain_rem_26 = run_removed_dec("2.6")
# Note: plain_hand in chamfer_runs.rs takes square ends (vol2 without end1); let's check both
b0 = (x0, Decimal(0), zc)
b1 = (x0, Decimal(0), -z0)
A2_26, _ = section_dec((Decimal(0), Decimal(0), Decimal(-1)), n_x, n_bot, Decimal("2.6"))
plain_sq_26 = A2_26 * (zc + z0)

refs = {
    "Stock": V_stock,
    "Link2_1.6": V_stock - rem_16,
    "Link3_2.45": V_stock - rem_245,
    "Plain_2.6": V_stock - plain_rem_26,
}
print(f"50-digit Link2_1.6  ref = {refs['Link2_1.6']:.20f} (rem={rem_16:.12f})")
print(f"50-digit Link3_2.45 ref = {refs['Link3_2.45']:.20f} (rem={rem_245:.12f})")
print(f"50-digit Plain_2.6  ref = {refs['Plain_2.6']:.20f} (with -Z end={plain_rem_26:.12f}, square={plain_sq_26:.12f})")

DM = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dm"
def load(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter="\t"))

bef = load(f"{DM}/item3_before.tsv")
tri = load(f"{DM}/item3_trial.tsv")
assert len(bef) == len(tri) == 36

print("\n=== FULL COMPARISON (36 rows: before vs trial) ===")
print(f"{'body':<11} {'placement':<18} {'link':<14} {'ref':>14} {'bef_w':>12} {'bef_s':>6} {'tri_w':>12} {'tri_s':>6} {'d_err(t-b)':>13} {'t_share':>10} {'in_step':>7} {'tri_diff'}")
tri_body_diffs = []
shares_over_1 = []
out_of_step = []
for b, t in zip(bef, tri):
    assert b["body"] == t["body"] and b["placement"] == t["placement"]
    body = t["body"]
    pl = t["placement"]
    ref = float(refs[body])
    bw, bs = float(b["written_v"]), float(b["step_v"])
    tw, ts = float(t["written_v"]), float(t["step_v"])
    br, tr = float(b["raw_v"]), float(t["raw_v"])
    be, te = float(b["err_v"]), float(t["err_v"])
    miss_t = abs(tr - ref)
    share_t = miss_t / te if te > 0 else float("inf")
    in_step = abs(tw - ref) <= ts + 1e-12
    diff_tri = (t["exact"] == "false") and (b["written_v"] != t["written_v"] or b["step_v"] != t["step_v"] or b["err_v"] != t["err_v"] or b["raw_v"] != t["raw_v"] or b["written_a"] != t["written_a"] or b["step_a"] != t["step_a"] or b["err_c"] != t["err_c"])
    if diff_tri:
        tri_body_diffs.append((body, pl, b, t))
    if share_t > 1.0:
        shares_over_1.append((body, pl, share_t, miss_t, te))
    if not in_step:
        out_of_step.append((body, pl, tw, ref, ts))
    print(f"{body:<11} {pl:<18} {t['link']:<14} {ref:14.6f} {bw:12.3f} {bs:6g} {tw:12.3f} {ts:6g} {te-be:+13.5e} {share_t:10.6f} {str(in_step):>7} {'DIFF!' if diff_tri else 'same' if t['exact']=='false' else 'exact'}")

print("\nSummary:")
print(f"  Triangle bodies differing (value/err/written/step/area/centre) between before and trial: {len(tri_body_diffs)}")
print(f"  Rows with share > 1: {len(shares_over_1)}")
print(f"  Rows with written outside step: {len(out_of_step)}")
for x in tri_body_diffs: print("  TRI_DIFF:", x[:2])
for x in shares_over_1: print("  SHARE>1:", x)
for x in out_of_step: print("  OUT_OF_STEP:", x)