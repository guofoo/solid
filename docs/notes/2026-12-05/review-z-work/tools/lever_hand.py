"""Reviewer Z's hand figure for the fillet's fill at the boss's foot on the web's top.
Web: circle b at the origin, circle 10 at d=100, outer tangents. Fillet radius R, concave,
on the boss wall (radius b) and the web top. At u from the wall the fillet stands
h(u) = R - sqrt(R^2 - (R-u)^2); its ring at radius b+u spans the angle inside the web.
fill = int_0^R h(u) (b+u) Theta(b+u) du, u = s^2 (the root at u=0), Simpson in s."""
from math import asin, acos, pi, sqrt
import sys
def fill(b, R, d=100., r2=10., n=400000):
    a = asin((b - r2) / d)
    phi = pi/2 - a
    def f(s):
        u = s*s
        h = R - sqrt(max(R*R - (R-u)**2, 0.))
        rho = b + u
        theta = 2*(phi - acos(b/rho))
        return h * rho * theta * 2*s
    top = sqrt(R); step = top/n
    tot = f(0) + f(top) + sum((4 if i % 2 else 2)*f(i*step) for i in range(1, n))
    return tot*step/3
if __name__ == '__main__':
    for b in [15., 16.5, 17.03, 17.125, 18.]:
        print(b, ' '.join(f'R{R}:{fill(b, R):.7f}' for R in [1., 2., 3., 4.]))
