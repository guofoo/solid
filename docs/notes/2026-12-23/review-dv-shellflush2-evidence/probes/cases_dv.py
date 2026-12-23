"""Review DV: each part of the probe as half-spaces on its face planes (unit frame), the
corner triples expected among the body's vertices, and the hand figures."""
import math, sys, os
from planes_dv import H, union, moved, shift, figures, point

def bot(tag='o'):
    return H((0, 0, -1), 0, 'bot', tag)


def boss_terms(s=0.25, wedge=False, loft=False, inset=0., L=20., W=8., h=12., yc=0.,
               bottom='o', top='f', extra=None, slope_tag='f', xm_tag='f'):
    right = 80 - 40 * s
    if loft:
        G = [bot(bottom), H((0, 1, 0.175), 70, 'yp'), H((0, -1, 0.175), 70, 'ym'), H((-1, 0, 0.2), 80, 'xm', xm_tag)]
    else:
        G = [bot(bottom), H((0, 1, 0), 70, 'yp'), H((0, -1, 0), 70, 'ym'),
             H((-1, 0, s), 80, 'xm', xm_tag) if wedge else H((-1, 0, 0), 80, 'xm', xm_tag)]
    S = H((1, 0, s), 80, 'S', slope_tag)
    D = H((0, 0, 1), 40, 'D')
    y0, y1 = yc - W / 2, yc + W / 2
    b0 = H((0, -1, 0), -y0, 'b0')
    b1 = H((0, 1, 0), y1, 'b1')
    x1v = right - inset
    x0 = H((-1, 0, 0), -(x1v - L), 'x0', xm_tag if abs(x1v - L + 80) < 1e-9 and not wedge and not loft else 'f')
    x1 = H((1, 0, 0), x1v, 'x1')
    T = H((0, 0, 1), 40 + h, 'T', top)
    T1 = G + [S, D]
    T3 = G + [b0, b1, x0, x1, T]
    terms = [T1, T3]
    if inset < 0:
        T3.append(H((0, 0, -1), -40, 'z40'))
    if inset <= 0:
        terms.append(G + [S, b0, b1, x0, T])
    corners = []
    if inset == 0:
        for b, yv in ((b0, y0), (b1, y1)):
            if abs(yv) < 70 - 1e-9:
                corners += [(S, D, b), (S, x1, b)]
    return terms, corners


def minimum_terms(**kw):
    return boss_terms(L=150., W=70., yc=35., **kw)


def mirror_x(terms, corners):
    f = lambda h: ((-h[0][0], h[0][1], h[0][2]), h[1], h[2], h[3])
    return [[f(x) for x in t] for t in terms], [tuple(f(x) for x in c) for c in corners]


def part(name):
    """(terms, corners, extra) in the unit frame."""
    if name in ('minimum', 'far', 'small', 'large'):
        return minimum_terms()
    if name == 'single':
        return boss_terms()
    if name == 'wedge':
        return boss_terms(wedge=True)
    if name == 'loft':
        return boss_terms(loft=True, s=0.2)
    if name == 'step':
        return boss_terms(W=140.)
    if name == 'half':
        return boss_terms(W=70., yc=35.)
    if name == 'strip':
        return boss_terms(L=150.)
    if name == 'closed':
        return boss_terms(bottom='f')
    if name == 'top':
        return boss_terms(bottom='f', top='o')
    if name == 'both':
        return boss_terms(top='o')
    if name == 'out0.1':
        return boss_terms(inset=-0.1)
    if name == 'in0.01':
        return boss_terms(inset=0.01)
    if name.startswith('slope') and name != 'slopeopen':
        return boss_terms(s=float(name[5:]))
    if name == 'draft':
        Gd = [bot(), H((1, 0, 0.25), 80, 'Sx'), H((-1, 0, 0.25), 80, 'Sxm'), H((0, 1, 0.25), 70, 'Sy'), H((0, -1, 0.25), 70, 'Sym')]
        D = H((0, 0, 1), 40, 'D')
        b0, b1 = H((0, -1, 0), 4, 'b0'), H((0, 1, 0), 4, 'b1')
        x0, x1, T = H((-1, 0, 0), -50, 'x0'), H((1, 0, 0), 70, 'x1'), H((0, 0, 1), 52, 'T')
        return [Gd + [D], [bot(), b0, b1, x0, x1, T], Gd + [b0, b1, x0, T]], [(Gd[1], D, b0), (Gd[1], x1, b0), (Gd[1], D, b1), (Gd[1], x1, b1)]
    if name == 'height1':
        return boss_terms(h=1.)
    if name == 'rib':
        return boss_terms()
    if name == 'mirrorX':
        return mirror_x(*boss_terms())
    if name == 'slopeopen':
        return minimum_terms(slope_tag='o')
    if name == 'twoopen':
        return minimum_terms(xm_tag='o')
    if name == 'topopen':
        return minimum_terms(bottom='f', top='o')
    if name == 'hole':
        return minimum_terms()
    G = [bot(), H((0, 1, 0), 70, 'yp'), H((0, -1, 0), 70, 'ym'), H((-1, 0, 0), 80, 'xm')]
    S = H((1, 0, 0.25), 80, 'S')
    D = H((0, 0, 1), 40, 'D')
    A = G + [S, D]
    if name == 'pocket':
        return [A + [H((1, 0, 0), 50, 'px0')], A + [H((-1, 0, 0), -70, 'px1')], A + [H((0, 1, 0), -4, 'py0')],
                A + [H((0, -1, 0), -4, 'py1')], A + [H((0, 0, 1), 28, 'pz')]], []
    if name == 'two':
        b0, b1 = H((0, -1, 0), 4, 'b0'), H((0, 1, 0), 4, 'b1')
        x0 = H((-1, 0, 0), -50, 'x0')
        x1 = H((1, 0, 0.1), 74, 'x1')
        T = H((0, 0, 1), 52, 'T')
        return [A, G + [b0, b1, x0, x1, T], G + [S, b0, b1, x0, T]], [(S, D, b0), (S, x1, b0), (S, D, b1), (S, x1, b1)]
    if name == 'chamfer':
        Gc = G + [H((1, 0, 0), 80, 'xp')]
        C = H((1, 0, 1), 110, 'C')
        b0, b1 = H((0, -1, 0), 4, 'b0'), H((0, 1, 0), 4, 'b1')
        x0, x1 = H((-1, 0, 0), -50, 'x0'), H((1, 0, 0), 70, 'x1')
        T = H((0, 0, 1), 52, 'T')
        return [Gc + [C, D], Gc + [b0, b1, x0, x1, T], Gc + [C, b0, b1, x0, T]], [(C, D, b0), (C, x1, b0), (C, D, b1), (C, x1, b1)]
    if name == 'twocorner':
        Sx, Sxm = H((1, 0, 0.25), 80, 'Sx'), H((-1, 0, 0.25), 80, 'Sxm')
        Sy, Sym = H((0, 1, 0.25), 70, 'Sy'), H((0, -1, 0.25), 70, 'Sym')
        Gd = [bot(), Sx, Sxm, Sy, Sym]
        x0, x1 = H((-1, 0, 0), -50, 'x0'), H((1, 0, 0), 70, 'x1')
        y0, y1 = H((0, -1, 0), -40, 'y0'), H((0, 1, 0), 60, 'y1')
        T = H((0, 0, 1), 52, 'T')
        terms = [Gd + [D], [bot(), x0, x1, y0, y1, T], [bot(), Sx, y0, y1, x0, T],
                 [bot(), Sy, x0, x1, y0, T], [bot(), Sx, Sy, x0, y0, T]]
        return terms, [(Sx, D, y0), (Sx, x1, y0), (Sy, D, x0), (Sy, y1, x0)]
    if name == 'riserslope':
        R = H((0, -1, 0.25), 10, 'R')
        x1, T = H((1, 0, 0), 70, 'x1'), H((0, 0, 1), 52, 'T')
        return [A, G + [R, x1, T], G + [S, R, T]], [(S, D, R), (S, x1, R)]
    if name == 'outward':
        So = H((1, 0, -0.25), 70, 'S')
        b0, x1, T = H((0, -1, 0), 0, 'b0'), H((1, 0, 0), 80, 'x1'), H((0, 0, 1), 52, 'T')
        return [G + [So, D], G + [So, b0, x1, T]], [(So, D, b0), (So, x1, b0)]
    if name == 'cutstep':
        return [A + [H((-1, 0, 0), -70, 'cx')], A + [H((0, 1, 0), 0, 'cy')], A + [H((0, 0, 1), 30, 'cz')]], []
    if name == 'twosteps':
        x1 = H((1, 0, 0), 70, 'x1')
        ba, Ta = H((0, -1, 0), 0, 'ba'), H((0, 0, 1), 52, 'Ta')
        bb, Tb = H((0, -1, 0), 20, 'bb'), H((0, 0, 1), 46, 'Tb')
        return [A, G + [ba, x1, Ta], G + [S, ba, Ta], G + [bb, x1, Tb], G + [S, bb, Tb]], [(S, D, bb), (S, x1, bb)]
    if name == 'chamfercorner':
        e = (70., 40.)
        dv = (10 / math.sqrt(1700), -40 / math.sqrt(1700))
        P1 = (e[0] - 2, e[1])
        P2 = (e[0] + 2 * dv[0], e[1] + 2 * dv[1])
        d = (P2[0] - P1[0], P2[1] - P1[1])
        n = (-d[1], 0, d[0])  # (x, z) normal pointing up-right
        if n[0] < 0:
            n = (-n[0], 0, -n[2])
        C = H(n, n[0] * P1[0] + n[2] * P1[1], 'C')
        b0, x1, T = H((0, -1, 0), 0, 'b0'), H((1, 0, 0), 70, 'x1'), H((0, 0, 1), 52, 'T')
        return [A + [C], G + [b0, x1, T], G + [S, b0, T]], [(C, D, b0), (S, C, b0), (S, x1, b0)]
    if name == 'pattern':
        terms = [A]
        corners = []
        x0, x1, T = H((-1, 0, 0), -50, 'x0'), H((1, 0, 0), 70, 'x1'), H((0, 0, 1), 52, 'T')
        for yc in (0., 30., 60.):
            b0, b1 = H((0, -1, 0), -(yc - 4), 'b0%d' % yc), H((0, 1, 0), yc + 4, 'b1%d' % yc)
            terms += [G + [b0, b1, x0, x1, T], G + [S, b0, b1, x0, T]]
            corners += [(S, D, b0), (S, x1, b0), (S, D, b1), (S, x1, b1)]
        return terms, corners
    raise KeyError(name)


FRAME = {'far': ((1e6, 0, 0), 1.0), 'small': ((0, 0, 0), 1e-3), 'large': ((0, 0, 0), 1e3)}


def hand(name, t):
    terms, corners = part(name)
    o, k = FRAME.get(name, ((0, 0, 0), 1.0))
    # the probe writes vertices relative to o, so the figures are computed in that frame
    terms_k = shift(terms, (0, 0, 0), k)
    f = figures(terms_k, t, scale=k * 100)
    if name == 'hole':
        r, h = 4.0, 40.0
        f['stockV'] -= math.pi * r * r * h
        f['stockA'] += 2 * math.pi * r * h - 2 * math.pi * r * r
        cav = math.pi * (r + t) ** 2 * (h - t)
        f['V'] -= math.pi * r * r * h - cav
        # body area: stock change, the opening loses the disc, the cavity's ceiling loses
        # the disc and gains the tube
        f['A'] += (2 * math.pi * r * h - 2 * math.pi * r * r) + math.pi * (r + t) ** 2 \
            - math.pi * (r + t) ** 2 + 2 * math.pi * (r + t) * (h - t)
    pts = []
    for c in corners:
        ck = shift([list(c)], (0, 0, 0), k)[0]
        pts.append(point(ck, t))
    return f, pts


if __name__ == '__main__':
    name, t = sys.argv[1], float(sys.argv[2])
    f, pts = hand(name, t)
    print(name, t, f, pts)
