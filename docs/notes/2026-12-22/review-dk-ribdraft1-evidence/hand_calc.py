from decimal import Decimal, getcontext
getcontext().prec = 50

def sqrt(x):
    return Decimal(x).sqrt()

def frustum_vol_area(w0, d0, kx, ky, h, u, bevel=Decimal(0), open_bottom=True):
    # Outer: u=0; Inner: u=t (height h already adjusted!)
    sx = (Decimal(1) + kx*kx).sqrt()
    sy = (Decimal(1) + ky*ky).sqrt()
    # Chamfer c along one vertical edge (40,30) only when kx=ky=0
    c = max(Decimal(0), bevel - (Decimal(2) - sqrt(2)) * u)
    # Section at z: W(z) = w0 - 2*sx*u - 2*kx*z, D(z) = d0 - 2*sy*u - 2*ky*z
    # Wait: let's integrate W(z)*D(z) analytically from 0 to h!
    W0 = w0 - 2*sx*u
    D0 = d0 - 2*sy*u
    # int_0^h (W0 - 2*kx*z)*(D0 - 2*ky*z) dz
    # = W0*D0*h - (W0*ky + D0*kx)*h^2 + (4/3)*kx*ky*h^3
    vol = W0*D0*h - (W0*ky + D0*kx)*h*h + Decimal(4)*kx*ky*h*h*h/Decimal(3) - (c*c/Decimal(2))*h
    bottom = W0*D0 - c*c/Decimal(2)
    Wh = W0 - 2*kx*h
    Dh = D0 - 2*ky*h
    top = Wh*Dh - c*c/Decimal(2)
    # Lateral area:
    # X-sides (normal has x,z; length along Y is D(z), slant along z is sx*dz):
    # Wait! On Loft (kx != ky), side at x = +W(z)/2 has normal proportional to (1, 0, kx),
    # so its slant height per dz is sx = sqrt(1+kx^2), and its width at z is D(z)!
    # Average D(z) over [0,h] is (D0 + Dh)/2!
    # So two X-sides area = 2 * ((D0+Dh)/2) * (h * sx) = (D0+Dh)*h*sx.
    # Two Y-sides area = 2 * ((W0+Wh)/2) * (h * sy) = (W0+Wh)*h*sy.
    # Chamfer removes c from one X-side and c from one Y-side and adds sqrt(2)*c (when kx=ky=0).
    lat = (D0 + Dh)*h*sx + (W0 + Wh)*h*sy - (Decimal(2) - sqrt(2))*c*h
    return vol, bottom, top, lat

def shell_step(w0, d0, kx, ky, H, sx_step, sy_step, h_step, is_pocket, bevel, t, open_top):
    # Outer (u=0)
    v0, b0, t0, l0 = frustum_vol_area(w0, d0, kx, ky, H, Decimal(0), bevel)
    if is_pocket:
        v_out = v0 - sx_step*sy_step*h_step
        a_out = b0 + t0 + l0 + 2*(sx_step + sy_step)*h_step
    else:
        v_out = v0 + sx_step*sy_step*h_step
        a_out = b0 + t0 + l0 + 2*(sx_step + sy_step)*h_step

    # Inner cavity (u=t)
    # Bottom z=0 is always open -> cavity starts at z=0.
    # If not pocket: shoulder moves down to H-t. Step walls move inward by t: (sx_step-2t) x (sy_step-2t).
    # Step top is at H+h_step (if open_top) or H+h_step-t (if closed), so cavity step height is h_step+t (open) or h_step (closed).
    # If pocket: pocket floor at H-h_step moves DOWN by t to H-h_step-t! Pocket walls move OUTWARD by t: (sx_step+2t) x (sy_step+2t).
    # Shoulder at H moves DOWN to H-t (if closed) or STAYS at H (if open_top, i.e. annulus opened!).
    # So pocket cavity intrusion depth below cavity shoulder is h_step (if closed) or h_step+t (if open_top)!
    if is_pocket:
        h_in = H if open_top else H - t
        v1, b1, t1, l1 = frustum_vol_area(w0, d0, kx, ky, h_in, t, bevel)
        pw, pd = sx_step + 2*t, sy_step + 2*t
        pdepth = h_step + t if open_top else h_step
        v_in = v1 - pw*pd*pdepth
        a_in = b1 + t1 + l1 + 2*(pw + pd)*pdepth
        open_area = b1 + (t1 - pw*pd if open_top else Decimal(0))
    else:
        h_in = H - t
        v1, b1, t1, l1 = frustum_vol_area(w0, d0, kx, ky, h_in, t, bevel)
        rw, rd = sx_step - 2*t, sy_step - 2*t
        rheight = h_step + t if open_top else h_step
        v_in = v1 + rw*rd*rheight
        a_in = b1 + t1 + l1 + 2*(rw + rd)*rheight
        open_area = b1 + (rw*rd if open_top else Decimal(0))

    V = v_out - v_in
    A = a_out + a_in - 2*open_area
    return V, A

cases = [
    ("0: Inward Draft + RibXZ + t=0.5 + 1 open", 80, 60, Decimal("0.03"), Decimal("0.03"), 40, 20, 12, 12, False, 0, Decimal("0.5"), False),
    ("A: Outward Draft + Boss + t=2 + 2 open", 80, 60, Decimal("-0.03"), Decimal("-0.03"), 40, 24, 16, 12, False, 0, Decimal("2"), True),
    ("B: Loft 80x60->72x54 + Pocket + t=1 + 1 open", 80, 60, Decimal("0.1"), Decimal("0.075"), 40, 24, 16, 12, True, 0, Decimal("1"), False),
    ("C: FineChamfer(1) + RibYZ + t=2 + 2 open", 80, 60, Decimal("0"), Decimal("0"), 40, 12, 20, 12, False, 1, Decimal("2"), True),
]
for name, w0, d0, kx, ky, H, sx, sy, hs, pock, bev, t, ot in cases:
    V, A = shell_step(Decimal(w0), Decimal(d0), kx, ky, Decimal(H), Decimal(sx), Decimal(sy), Decimal(hs), pock, Decimal(bev), t, ot)
    print(f"{name}\n  V = {V:.12f}  (3dp: {V:.3f})\n  A = {A:.12f}  (3dp: {A:.3f})")

# Nested Shell 4a: Inward Draft (80x60, H=40, k=0.03) + RibXZ (20x12x12),
# Shell 1 (t1=5, bottom z=0 open) -> Shell 2 (t2=1, Rib top z=52 open, bottom rim z=0 CLOSED!)
def nested_top_open(k, t1, t2):
    # Outer skin of Shell 1 (u=0, z in [0, 40], Rib z in [40, 52])
    def full_skin(u, z_lo, rib_top_open):
        # z runs from z_lo to 40-u
        # W(z) = 80 - 2*s*u - 2*k*z, D(z) = 60 - 2*s*u - 2*k*z
        s = (Decimal(1) + k*k).sqrt()
        h = (Decimal(40) - u) - z_lo
        W0 = Decimal(80) - 2*s*u - 2*k*z_lo
        D0 = Decimal(60) - 2*s*u - 2*k*z_lo
        Wh = W0 - 2*k*h
        Dh = D0 - 2*k*h
        v_f = W0*D0*h - (W0 + D0)*k*h*h + Decimal(4)*k*k*h*h*h/Decimal(3)
        bot = W0*D0
        top = Wh*Dh
        lat = (D0 + Dh + W0 + Wh)*h*s
        rw, rd = Decimal(20) - 2*u, Decimal(12) - 2*u
        rh = Decimal(12) + u if rib_top_open else Decimal(12)
        v_r = rw * rd * rh
        a_r = 2 * (rw + rd) * rh
        return v_f + v_r, bot + top + lat + a_r, bot, rw*rd

    v0, a0, b0, _ = full_skin(Decimal(0), Decimal(0), False)
    v1, a1, b1, _ = full_skin(t1, Decimal(0), False)
    v_sh1 = v0 - v1
    a_sh1 = a0 + a1 - 2*b1

    # Shell 2 cavity: bottom z_lo = t2 (closed bottom rim moved up by t2!).
    # Outer wall of cavity is at u = t2 (with Rib top OPEN at z = 52!).
    # Inner wall of cavity (pushed outward from Shell 1's inner wall u = t1 by t2) is at u = t1 - t2 (closed Rib top at z = 52 - t1 + t2!).
    # Note: bottom of cav2 is an annulus at z = t2 between u = t2 and u = t1 - t2!
    # Wait: at z = t2, the outer skin of cav2 has bottom b_a and inner skin of cav2 has bottom b_b, so cav2's bottom annulus has area b_a - b_b (which is closed, i.e., adds b_a - b_b to interior surface area)!
    va, aa, ba, ra = full_skin(t2, t2, True)
    vb, ab, bb, _ = full_skin(t1 - t2, t2, False)
    v_cav2 = va - vb
    # Surface area of cav2:
    # outer surface of cav2 (minus its bottom ba, minus its open top ra): aa - ba - ra
    # inner surface of cav2 (minus its bottom bb): ab - bb
    # bottom annulus of cav2: ba - bb
    # Removing open top ra from Shell 1's Rib roof: -ra
    # Total A = a_sh1 - ra + (aa - ba - ra) + (ab - bb) + (ba - bb) = a_sh1 + aa + ab - 2*bb - 2*ra
    return v_sh1 - v_cav2, a_sh1 + aa + ab - 2*bb - 2*ra

v_n, a_n = nested_top_open(Decimal("0.03"), Decimal("5"), Decimal("1"))
print(f"4a nested top_open (t1=5, t2=1):\n  V = {v_n:.12f}\n  A = {a_n:.12f}")
