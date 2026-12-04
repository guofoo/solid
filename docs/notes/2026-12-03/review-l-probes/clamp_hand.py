# Hand figure: a 1 mm (equal) chamfer on a bore rim of radius r, interrupted by a 2 mm slit
# (walls at x = +-1) through the top of the bore. Per rim:
#   V = pi (r + 1/3) - 2 * integral_r^{r+1} (1 - (rho - r)) rho asin(1/rho) d rho
# Method A: Simpson in rho. Method B: 2D midpoint grid in x, y over the ring, depth = 1 - (rho - r).
import math
def a(r, n=200000):
    f=lambda rho:(1-(rho-r))*rho*math.asin(1/rho)
    h=1/n; s=f(r)+f(r+1)
    for i in range(1,n): s+=(4 if i%2 else 2)*f(r+i*h)
    return math.pi*(r+1/3)-2*s*h/3
def b(r, n=4000):
    # removed volume where |x| >= 1 or below the centre (y<0 relative to bore centre)
    tot=0.0; R=r+1; h=2*R/n
    for i in range(n):
        x=-R+(i+.5)*h
        for j in range(n):
            y=-R+(j+.5)*h
            rho=math.hypot(x,y)
            if r<=rho<=R and not (abs(x)<1 and y>0): tot+=(1-(rho-r))
    return tot*h*h
for r in (10.,12.):
    A=a(r); B=b(r)
    print(f"r={r}: per rim A={A:.6f} B={B:.4f}; two rims A={2*A:.6f}; full ring would be {math.pi*(r+1/3):.6f}")
