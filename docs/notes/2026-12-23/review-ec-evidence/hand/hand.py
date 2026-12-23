# Hand figures from the document's numbers. Box 60x10x40 centred at origin (x -30..30, y -5..5, z -20..20).
# Cylinder axis y, y 5..15, centre (cx, cz), radius R. Finish on the box's front top edge (y=5, z=20).
import math
def foot_area_in(cx, cz, R, x0, x1, z0, z1, n=200000):
    # area of {x in [x0,x1], z in [z0,z1]} inside the circle, by integration in x (midpoint, bounded n)
    a = 0.0
    h = (x1 - x0) / n
    for i in range(n):
        x = x0 + (i + 0.5) * h
        dx = x - cx
        if abs(dx) >= R: continue
        s = math.sqrt(R*R - dx*dx)
        lo, hi = max(z0, cz - s), min(z1, cz + s)
        if hi > lo: a += (hi - lo) * h
    return a
def seg(R, d): return R*R*math.acos(d/R) - d*math.sqrt(R*R - d*d)
print("segment check R=10 d=9:", seg(10,9), "half", seg(10,9)/2, " d=8:", seg(10,8), "half", seg(10,8)/2)
rows = [
 # label, cx, cz, R, size, kind, x0, x1 (picked edge piece)
 ("c10_F2_half", 0,10,10, 2,"F",-30,0),
 ("c10_C1_half", 0,10,10, 1,"C",-30,0),
 ("z12_F2_half", 0,12,10, 2,"F",-30,-6),
 ("z12_C1_half", 0,12,10, 1,"C",-30,-6),
 ("z14_F2_half", 0,14,10, 2,"F",-30,-8),
 ("z14_C1_half", 0,14,10, 1,"C",-30,-8),
 ("z9.5_F2", 0,9.5,10, 2,"F",-30,30),
 ("z9.5_C1", 0,9.5,10, 1,"C",-30,30),
 ("x10_F2_half", 10,10,10, 2,"F",-30,10),
 ("x10_C1_half", 10,10,10, 1,"C",-30,10),
 ("r5_F2_half", 0,15,5, 2,"F",-30,0),
 ("r5_C1_half", 0,15,5, 1,"C",-30,0),
 ("x10_F2_whole", 10,10,10, 2,"F",-30,30),
 ("r5_C1_whole", 0,15,5, 1,"C",-30,30),
]
print("label\tstock_exact\tL\tbox_cut\thand_V(box-only finish)\tgouge_ceiling_area(true circle)\tgouge_V\tstraight_cut_with_gouge_V")
for (lab,cx,cz,R,s,k,x0,x1) in rows:
    stock = 24000 + 10*math.pi*R*R
    L = x1 - x0
    cut = (1-math.pi/4)*s*s*L if k=="F" else 0.5*s*s*L
    g = foot_area_in(cx,cz,R,x0,x1,20-s,20)
    print(f"{lab}\t{stock:.6f}\t{L}\t{cut:.6f}\t{stock-cut:.6f}\t{g:.4f}\t{g*s:.4f}\t{stock-cut-g*s:.6f}")
