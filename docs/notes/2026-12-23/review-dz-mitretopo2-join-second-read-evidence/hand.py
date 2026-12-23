# Review DZ's own hand for shell_flush's Single and Draft (inset 0, boss 20 x 8 x 12, open bottom).
# Outer minus inner, the inner by planes shifted inward by t: P_t (prism or frustum) U Q (boss column) U W (wedge at the flush seam).
import math, sys
def fig(shape, s, t, L=20., Wd=8., Hb=12.):
    r = math.sqrt(1 + s*s)
    xt = 80 - 40*s                      # top right edge, the boss's right face
    b = Wd - 2*t                        # band width inside the boss
    H = 40 - t
    w = t*(1 + s - r)                   # wedge base
    zs = H + (w/s if s > 0 else 0.)     # z*: slope plane meets boss plane
    if shape == 'Single':
        Vo = 140*40*(160 - 20*s) + L*Wd*Hb
        Ao = 2*160*140 - 40*s*140 + 40*140 + 40*r*140 + 2*40*(160 - 20*s) + 2*(L + Wd)*Hb
        a = -80 + t; C = 80 - t*r; Ly = 140 - 2*t
        Vp = Ly*(H*(C - a) - s*H*H/2)
        T = H*(C - a) - s*H*H/2
        Ap = (C - a)*Ly + H*Ly + 2*T + H*r*Ly + (C - s*H - a)*Ly
        Bi = (C - a)*Ly
    else:  # Draft: all four sides at slope s
        Vo = sum(1 for _ in [0]) * 0
        # exact integral of (160-2sz)(140-2sz) over 0..40
        f = lambda z: 160*140*z - (160+140)*s*z*z + 4*s*s*z**3/3
        Vo = f(40) + L*Wd*Hb
        Ao = 160*140 + (160 - 80*s)*(140 - 80*s) + 2*40*r*(280 - 80*s)/2 + 2*40*r*(320 - 80*s)/2 + 2*(L + Wd)*Hb
        C = 80 - t*r; D = 70 - t*r
        g = lambda z: 4*(C*D*z - (C + D)*s*z*z/2 + s*s*z**3/3)
        Vp = g(H)
        Ap = 4*C*D + 4*(C - s*H)*(D - s*H) + 2*H*r*(2*D - s*H) + 2*H*r*(2*C - s*H)
        Bi = 4*C*D
    Vq = (L - 2*t)*b*Hb
    Vw = (w*w/(2*s) if s > 0 else 0.)*b
    Vi = Vp + Vq + Vw
    Ai = Ap - (L - 2*t + w)*b + (zs - H)*r*b + (52 - t - zs)*b + Hb*b + (L - 2*t)*b + 2*Hb*(L - 2*t) + (w*w/s if s > 0 else 0.)
    return Vo - Vi, Ao + Ai - 2*Bi
if __name__ == '__main__':
    for row in [('Single',0.01,0.05),('Single',0.05,0.05),('Draft',0.25,0.05),('Draft',0.25,1.)]:
        print(row, '%.10f %.10f' % fig(*row))
