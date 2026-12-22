#!/usr/bin/python3
# Review CU: hand figures for the five Chamfer bodies under two laws.
# Law C: Size d along each face. Law S (main): setback d/tan(alpha/2) along each face.
# Each loss is a triangle cross-section (legs s, s; included interior angle alpha)
# integrated against the width the shape gives at that point (exact: width is linear
# in y, so area * width(centroid)), or Pappus for the round Loft.
from math import *

F = 40 * (128 + 240 + 450) / 3           # flat Loft 16x8 -> 30x15 over 40
R = 40 * pi * (64 + 120 + 225) / 3       # round Loft r 8 -> 15 over 40
bz = 3.5 / 40                            # z half-width slope
bx = 7 / 40                              # x half-width slope (and round radius slope)

def law(alpha, d, which):
    return d if which == "C" else d / tan(alpha / 2)

out = {}
for which in ("C", "S"):
    # Flat top long edge (z = 7.5 at y = 40): alpha = 90 - atan(bz)
    a = pi / 2 - atan(bz); s = law(a, 1, which)
    c = 1 / hypot(1, bz)                 # cos of wall lean: dy per unit along wall
    area = 0.5 * s * s * sin(a)
    ybar = (40 + 40 + 40 - s * c) / 3
    flat_ch = area * (16 + 0.35 * ybar)
    # Round top rim: alpha = 90 - atan(bx)
    a = pi / 2 - atan(bx); s = law(a, 1, which)
    c = 1 / hypot(1, bx); sn = bx * c
    area = 0.5 * s * s * sin(a)
    rbar = (15 + (15 - s) + (15 - s * sn)) / 3
    round_ch = 2 * pi * rbar * area
    # Bottom edge (z = 4 at y = 0): alpha = 90 + atan(bz)
    a = pi / 2 + atan(bz); s = law(a, 1, which)
    c = 1 / hypot(1, bz)
    area = 0.5 * s * s * sin(a)
    ybar = (0 + 0 + s * c) / 3
    bottom = area * (16 + 0.35 * ybar)
    # Side corner edge between +X wall and +Z wall
    n1 = (1, -bx, 0); n2 = (0, -bz, 1)
    cosn = (n1[0]*n2[0] + n1[1]*n2[1] + n1[2]*n2[2]) / (hypot(*n1) * hypot(*n2))
    a = pi - acos(cosn); s = law(a, 1, which)
    side = 0.5 * s * s * sin(a) * 40 * sqrt(1 + bx * bx + bz * bz)
    # Square: prism 16x8x40, top edge 90 deg
    a = pi / 2; s = law(a, 1, which)
    square = 0.5 * s * s * 16
    out[which] = dict(flat_ch=flat_ch, round_ch=round_ch, bottom=bottom, side=side, square=square)
    print(f"law {which}: losses flat_ch {flat_ch:.12f} round_ch {round_ch:.12f} bottom {bottom:.12f} side {side:.12f} square {square:.12f}")
    print(f"law {which}: volumes Chamfer(F) {F-flat_ch:.10f} Chamfer(R) {R-round_ch:.10f} Bottom {F-bottom:.10f} Side {F-side:.10f} Square {5120-square:.10f}")
print(f"F {F:.10f} R {R:.10f}")
print("alpha flat top", degrees(pi/2-atan(bz)), "round", degrees(pi/2-atan(bx)), "bottom", degrees(pi/2+atan(bz)))
