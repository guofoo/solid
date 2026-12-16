import math
def simpson(f, a, b, n=20000):
    h = (b - a) / n; s = f(a) + f(b)
    for i in range(1, n): s += f(a + i * h) * (4 if i % 2 else 2)
    return s * h / 3
def seg_area(r, c):  # area of circle radius r with x >= -c
    if c >= r: return math.pi * r * r
    return math.pi * r * r - (r * r * math.acos(c / r) - c * math.sqrt(r * r - c * c))
r = lambda y: 8 + 7 * y / 40
rc = simpson(lambda y: seg_area(r(y), 10), 0, 20)
print('circle cut: box 24000 - removed', rc, '=', 24000 - rc)
a = lambda y: 8 + 7 * y / 40; b = lambda y: 4 + 3.5 * y / 40
rr = simpson(lambda y: (a(y) + min(a(y), 10)) * 2 * b(y), 0, 20)
print('rect cut: 24000 - removed', rr, '=', 24000 - rr)
V = 40 / 3 * (128 + math.sqrt(128 * 450) + 450)
print('rect pattern', 3 * V, 'rect mirror', 2 * V)
