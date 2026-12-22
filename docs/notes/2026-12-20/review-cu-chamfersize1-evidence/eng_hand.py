#!/usr/bin/python3
# Review CU: a line-by-line port of the trial's flat_pair_trio_hand (about.rs), to compare
# its figures at full precision with slices.py.
from math import *

def flat_pair_trio_hand(hole, k):
    a, b = 7 / 40, 3.5 / 40
    u, w = hypot(a, 1), hypot(b, 1)
    r = 2.
    yc = r
    zc = 4 + b * yc - r * w
    phi_max = pi / 2 - atan(b)
    y_tan = yc - r * cos(phi_max)
    sin_as = sqrt(1 - ((a * b) / (u * w)) ** 2)
    bevel_factor = sqrt(w * w + (a * w + b * u) ** 2 + u * u) / hypot(u, w)
    phi_ch = asin(1 - sin_as / r) - atan(b)
    y_exit = (5.5 - 4) / b

    def disk(zmax):
        if hole is None:
            return (0., 0., 0., 0., 0.)
        cx, cz = hole
        hr = 2.5
        if zmax >= cz + hr:
            area = pi * hr * hr
            return (area, area * cx, area * cz, 2 * pi * hr, 0.)
        if zmax <= cz - hr:
            return (0., 0., 0., 0., 0.)
        phi = acos(max(-1., min(1., (zmax - cz) / hr)))
        s, c = sin(phi), cos(phi)
        above = hr * hr * (phi - s * c)
        zm_above = (2 / 3) * hr ** 3 * s ** 3
        area = pi * hr * hr - above
        return (area, area * cx, area * cz - zm_above, 2 * hr * (pi - phi), 2 * hr * s)

    v = mx = my = mz = a_lat = 0.
    n = 400
    for p0, p1 in [(0., phi_ch), (phi_ch, phi_max)]:
        dp = (p1 - p0) / n
        for i in range(n + 1):
            phi = p0 + i * dp
            wt = (1 if i in (0, n) else (4 if i % 2 == 1 else 2)) * (dp / 3)
            y = yc - r * cos(phi)
            dy = r * sin(phi)
            zf = zc + r * sin(phi)
            x, z = 8 + a * y, 4 + b * y
            rem = max(sin_as - (z - zf) / w, 0.)
            px, pz = u * rem, w * rem
            a_rect = (2 * x) * (zf + z)
            iz_rect = a_rect * 0.5 * (zf - z)
            a_ch = 0.5 * px * pz
            ix_ch, iz_ch = a_ch * (x - px / 3), a_ch * (zf - pz / 3)
            a_h, ix_h, iz_h, arc_h, chord_h = disk(zf)
            area = a_rect - a_ch - a_h
            v += wt * area * dy
            mx += wt * (-ix_ch - ix_h) * dy
            my += wt * (y * area) * dy
            mz += wt * (iz_rect - iz_ch - iz_h) * dy
            a_lat += wt * ((((zf + z) * u + (zf + z - pz) * u + (2 * x) * w + hypot(px, pz) * bevel_factor + arc_h) * dy)
                           + (2 * x - px - chord_h) * r)
    for y0, y1 in [(y_tan, y_exit), (y_exit, 40.)]:
        h = (y1 - y0) / n
        for i in range(n + 1):
            y = y0 + i * h
            wt = (1 if i in (0, n) else (4 if i % 2 == 1 else 2)) * (h / 3)
            x, z = 8 + a * y, 4 + b * y
            px, pz = u * sin_as, w * sin_as
            a_rect = 4 * x * z
            a_ch = 0.5 * px * pz
            ix_ch, iz_ch = a_ch * (x - px / 3), a_ch * (z - pz / 3)
            a_h, ix_h, iz_h, arc_h, chord_h = disk(z)
            area = a_rect - a_ch - a_h
            v += wt * area
            mx += wt * (-ix_ch - ix_h)
            my += wt * (y * area)
            mz += wt * (-iz_ch - iz_h)
            a_lat += wt * ((2 * z) * u + (2 * z - pz) * u + (2 * x) * w + (2 * x - px - chord_h) * w
                           + hypot(px, pz) * bevel_factor + arc_h)

    def cap(y, zf):
        x, z = 8 + a * y, 4 + b * y
        rem = max(sin_as - (z - zf) / w, 0.)
        return (2 * x) * (zf + z) - 0.5 * u * w * rem * rem - disk(zf)[0]
    area = a_lat + cap(0., zc) + cap(40., 7.5)
    vk = v * k ** 3
    return [30 * k, 40 * k, 15 * k, vk, vk / 1000, area * k * k, mx / v * k, my / v * k, mz / v * k]

for name, hole in [('Pair', None), ('Trio00', (0., 0.)), ('Trio33', (3., 3.))]:
    r = flat_pair_trio_hand(hole, 1.)
    print(f"{name} eng-hand V={r[3]:.9f} A={r[5]:.9f} C=({r[6]:.9f},{r[7]:.9f},{r[8]:.9f})")
