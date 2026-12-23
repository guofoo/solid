# The architect's own hand figure for a Shell of a convex flat-sided Loft between polygons joined corner to corner.
# Cavity = every point of the stock at least t inside every kept face's plane (planes' offset), open faces not offset.
import math
def reg(n, r, c):
    return [(c[0]+r*math.cos(2*math.pi*k/n), c[1]+r*math.sin(2*math.pi*k/n)) for k in range(n)]
def area(p):
    return 0.5*sum(p[i][0]*p[(i+1)%len(p)][1]-p[(i+1)%len(p)][0]*p[i][1] for i in range(len(p)))
def clip(poly, ux, uy, c):
    out=[]
    for i in range(len(poly)):
        a=poly[i]; b=poly[(i+1)%len(poly)]
        da=ux*a[0]+uy*a[1]-c; db=ux*b[0]+uy*b[1]-c
        if da<=0: out.append(a)
        if (da<0 and db>0) or (da>0 and db<0):
            s=da/(da-db); out.append((a[0]+(b[0]-a[0])*s, a[1]+(b[1]-a[1])*s))
    return out
def planes(rings, t):
    # every side face of every band: (ux, uy, slope, intercept) of ux*x+uy*y <= slope*z+intercept, offset inward by t
    out=[]
    for k in range(len(rings)-1):
        (z0,a),(z1,b)=rings[k],rings[k+1]; n=len(a)
        cx=sum(p[0] for p in a)/n; cy=sum(p[1] for p in a)/n
        for i in range(n):
            j=(i+1)%n
            p0=(a[i][0],a[i][1],z0); e1=(a[j][0]-a[i][0],a[j][1]-a[i][1],0.0); e2=(b[i][0]-a[i][0],b[i][1]-a[i][1],z1-z0)
            cr=(e1[1]*e2[2]-e1[2]*e2[1], e1[2]*e2[0]-e1[0]*e2[2], e1[0]*e2[1]-e1[1]*e2[0])
            L=math.sqrt(sum(x*x for x in cr)); nv=[x/L for x in cr]
            # outward: away from the ring's centre at z0
            if nv[0]*(cx-p0[0])+nv[1]*(cy-p0[1])+nv[2]*(z0-p0[2])>0: nv=[-x for x in nv]
            d=nv[0]*p0[0]+nv[1]*p0[1]+nv[2]*p0[2]-t
            h=math.hypot(nv[0],nv[1]); out.append((nv[0]/h, nv[1]/h, -nv[2]/h, d/h))
    return out
def slice_area(pl, z):
    B=1e6; poly=[(-B,-B),(B,-B),(B,B),(-B,B)]
    for ux,uy,s,c in pl:
        poly=clip(poly,ux,uy,s*z+c)
        if len(poly)<3: return 0.0
    return max(area(poly),0.0)
def integ(f, a, b, panels):
    h=(b-a)/panels; tot=0.0
    for p in range(panels):
        z0=a+p*h; z1=z0+h; tot+=(h/6)*(f(z0)+4*f(0.5*(z0+z1))+f(z1))
    return tot
def stock(rings):
    pl=planes(rings,0.0); tot=0.0
    for k in range(len(rings)-1):
        tot+=integ(lambda z: slice_area(pl,z), rings[k][0], rings[k+1][0], 64)
    return tot
def shell(rings, t, top, bot):
    pl=planes(rings,t); zl=rings[0][0]+(0 if bot else t); zh=rings[-1][0]-(0 if top else t)
    # the cavity's slice area is piecewise quadratic; many panels make the kinks harmless
    return stock(rings)-integ(lambda z: slice_area(pl,z), zl, zh, 20000)
hex2=[(0.,reg(6,22.,(0.,0.))),(26.,reg(6,14.,(7.,-4.)))]
hex3=[(0.,reg(6,20.,(0.,0.))),(12.,reg(6,26.,(4.,0.))),(24.,reg(6,16.,(8.,0.)))]
rows=[("hex2_lean_top_0.5",hex2,0.5,True,False,2048.081,2047.968),("hex2_lean_both_2.0",hex2,2.0,True,True,5530.568,5528.993),
      ("hex3_top_0.5",hex3,0.5,True,False,2328.878,2327.827),("hex3_top_2.0",hex3,2.0,True,False,8678.818,8664.016),
      ("hex3_bot_1.0",hex3,1.0,False,True,4198.451,4197.373),("hex3_both_1.5",hex3,1.5,True,True,5339.517,5328.467)]
print("stock hex2 %.6f (closed form %.6f)  stock hex3 %.6f" % (stock(hex2), (3*math.sqrt(3)/2)*(26/3)*(22*22+22*14+14*14), stock(hex3)))
for name,r,t,top,bot,rev,built in rows:
    v=shell(r,t,top,bot)
    print("%-20s mine %.3f  reviewer's hand %.3f  built %.3f  mine-reviewer %+.3f  mine-built %+.3f" % (name,v,rev,built,v-rev,v-built))
