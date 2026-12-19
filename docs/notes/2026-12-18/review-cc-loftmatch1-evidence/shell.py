import math,cmath
# At height z intersect all face halfplanes at z+sin(t) inset by cos(t),
# the disk of the unit ball at that height. Continue the side past the open top.
def inside(z,n):
    p=[1+1j,-1+1j,-1-1j,1-1j]
    p=[a*25 for a in p]
    for j in range(-n,n+1):
        a=math.pi*j/(2*n)
        e=1+(cmath.exp(1j*math.radians(20))-1)*(z+math.sin(a))/25
        h=15*abs(e)-math.cos(a)
        u=e.conjugate()/abs(e)
        for k in range(4):
            poly=[]
            x=p[-1]
            dx=(u*x).real-h
            for y in p:
                dy=(u*y).real-h
                if (dx<0)!=(dy<0):poly.append(x+(y-x)*dx/(dx-dy))
                if dy<0:poly.append(y)
                x,dx=y,dy
            p=poly;u*=1j
    return sum((x.conjugate()*y).imag for x,y in zip(p,p[1:]+p[:1]))/2
for n in [12,24,48,96]:
    insidevol=sum(inside(1+j*24/n,n)*(1 if j in [0,n] else 2 if j%2==0 else 4) for j in range(n+1))*8/n
    print(n,7500*(2+math.cos(math.radians(20)))-insidevol,flush=True)
