# The lever's hand figures, as kernel_tangent_end.rs works them (outline_area, fill), the fill also
# with 20x the Simpson panels, and the union of the engine's actual inputs (Sketch 2 still holding
# the stale part arc does not matter: only the circle's centre and radius reach the kernel).
import math
WEB = 8.
def outline_area(r1, r2, d):
    a = math.asin((r1 - r2) / d)
    return math.sqrt(d*d - (r1-r2)**2) * (r1 + r2) + r1*r1*(math.pi/2 + a) + r2*r2*(math.pi/2 - a)
def fill(b, r2, d, rr, n=4000):
    a = math.asin((b - r2) / d)
    def f(s):
        u = s*s; h = rr - s*math.sqrt(max(2*rr - u, 0.))
        theta = 2*(math.pi/2 - a - math.acos(b/(b+u)))
        return h*(b+u)*theta*2*s
    top = math.sqrt(rr); step = top/n
    tot = f(0) + f(top) + sum((4 if i % 2 else 2)*f(i*step) for i in range(1, n))
    return tot*step/3
for r in (16.5, 18.):
    union = outline_area(r, 10., 100.)*WEB + math.pi*r*r*2*4.
    print(f"r {r}: union by hand {union:.6f}; fill {fill(r,10.,100.,3.):.9f} (n=80000: {fill(r,10.,100.,3.,80000):.9f}); union+fill {union+fill(r,10.,100.,3.):.6f}")
