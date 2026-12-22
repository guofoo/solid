#!/usr/bin/python3
# Review CU: hand figures of three constant-angle Chamfers (no Fillet), at Size along each face
# (law C) and at Size/tan(a/2) (law S), as a triangular prism between the two end planes:
# removal = A * (length of the centroid line between the end planes).
from math import *
def unit(v): l=sqrt(sum(x*x for x in v)); return [x/l for x in v]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def prism(t1, t2, s, length_of_centroid):
    alpha = acos(dot(t1,t2)); A = 0.5*s*s*sin(alpha)
    c = [(t1[i]+t2[i])*s/3 for i in range(3)]
    return A*length_of_centroid(c), alpha
def both(name, t1, t2, size, L, stock):
    alpha = acos(dot(t1,t2))
    for law, s in (("C", size), ("S", size/tan(alpha/2))):
        r, _ = prism(t1, t2, s, L)
        print(f"{name} size={size} law {law}: setback {s:.6f} removal {r:.6f} body {stock - r:.6f}  (alpha {degrees(alpha):.6f})")
a, b = 7/40, 3.5/40
# Loft stock 16x8 -> 30x15 over 40: V = h/3 (A0 + A1 + sqrt(A0 A1)) only for similar sections (they are: ratio 15/8)
A0, A1 = 128., 450.
stock = 40/3*(A0 + A1 + sqrt(A0*A1))
print(f"Loft stock {stock:.9f}")
# bottom +X edge, along z, faces bottom (leg -x) and +X wall (leg (a,1,0)/u); ends: z = +-(4 + b y)
both("Loft.bottomX", [-1,0,0], unit([a,1,0]), 3.5, lambda c: 2*(4 + b*c[1]), stock)
both("Loft.bottomX", [-1,0,0], unit([a,1,0]), 1.0, lambda c: 2*(4 + b*c[1]), stock)
# Taper 20x10 -> 12x6 over 30; top +Z edge at y=30 z=3, along x; legs: top (0,0,-1), +Z wall down (0,-30,2)/|.|; ends x = +-(10 - 4y/30)
At0, At1 = 200., 72.
tstock = 30/3*(At0 + At1 + sqrt(At0*At1))
print(f"Taper stock {tstock:.9f}")
both("Taper.topZ", [0,0,-1], unit([0,-30,2]), 1.0, lambda c: 2*(10 - 4*(30 + c[1])/30), tstock)
