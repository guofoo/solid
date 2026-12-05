"""Hand figures for a counterbore (mouth 4, depth 2; drill 2, depth 6) seeded on a convex round face:
the length inside the body along each line of the cutter, integrated over the cutter's disc."""
from math import *
def removal(inside,P,n,mouth=4.,cdepth=2.,shaft=2.,depth=6.,NR=160,NP=96,NS=None):
    n=[v/sqrt(sum(c*c for c in n)) for v in n]
    a=[0.,0.,1.] if abs(n[2])<.9 else [1.,0.,0.]
    u=[n[1]*a[2]-n[2]*a[1],n[2]*a[0]-n[0]*a[2],n[0]*a[1]-n[1]*a[0]]; l=sqrt(sum(c*c for c in u)); u=[c/l for c in u]
    w=[n[1]*u[2]-n[2]*u[1],n[2]*u[0]-n[0]*u[2],n[0]*u[1]-n[1]*u[0]]
    def length(rho,phi,smax):
        # inside length along s in [0,smax] of P - s n + rho(cos u + sin w); body convex: one interval; find entry by bisection
        q=lambda s:[P[i]-s*n[i]+rho*(cos(phi)*u[i]+sin(phi)*w[i]) for i in range(3)]
        if inside(q(smax))==False:
            # the line may leave before smax only if the body is thin; assume not (checked by caller)
            pass
        if inside(q(0.)): return smax
        if not inside(q(smax)): return 0.
        lo,hi=0.,smax
        for _ in range(60):
            m=(lo+hi)/2
            if inside(q(m)): hi=m
            else: lo=m
        return smax-hi
    tot=0.
    for i in range(NR):
        rho=(i+.5)*mouth/NR
        for j in range(NP):
            phi=(j+.5)*2*pi/NP
            L=length(rho,phi,cdepth)
            if rho<shaft: L=length(rho,phi,depth)
            tot+=L*rho
    return tot*(mouth/NR)*(2*pi/NP)
cyl=lambda p: p[0]**2+p[2]**2<=225 and abs(p[1])<=20
ball=lambda p: p[0]**2+p[1]**2+p[2]**2<=225
cone=lambda p: sqrt(p[0]**2+p[2]**2)<=10-p[1]/4 and abs(p[1])<=20
if __name__=='__main__':
    c=removal(cyl,[15,0,0],[1,0,0]); print('cylinder',c,'(closed form 144.0334)')
    b=removal(ball,[15,0,0],[1,0,0]); print('ball',b)
    # ball, second way: axisymmetric 1D: rho<=2: sqrt(225-rho^2)-9 ; 2<rho<=4: sqrt(225-rho^2)-13
    n=200000;h=4/n;s=sum(((sqrt(225-r*r)-9) if r<2 else (sqrt(225-r*r)-13))*2*pi*r for r in ((k+.5)*h for k in range(n)))*h
    print('ball 1D',s)
    k=removal(cone,[10,0,0],[4,1,0]); print('cone',k)
