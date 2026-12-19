from math import *
def integrate(f,l,r):
    return (r-l)*(f(l)+4*f((l+r)/2)+f(r))/6
def stock(w,d,u,v,h,t,closed=False):
    a=(u-w)/(2*h);b=(v-d)/(2*h)
    sx,sz=hypot(1,a),hypot(1,b)
    def layer(t,r):
        X=lambda y:w+2*(a*y-t*sx)
        Z=lambda y:d+2*(b*y-t*sz)
        P=lambda y:X(y)*Z(y)
        V=integrate(P,t,r); M=integrate(lambda y:y*P(y),t,r)
        A=integrate(lambda y:2*(sx*Z(y)+sz*X(y)),t,r)+P(t)+(-1 if t and not closed else 1)*P(r)
        return V,M,A
    V,M,A=layer(0,h)
    if t:
        i,j,k=layer(t,h-t if closed else h)
        return V-i,A+k,(M-j)/(V-i)
    return V,A,M/V
for row in [(16,8,30,15,40,2),(32,16,60,30,80,4),(80,40,150,75,200,20),(32,16,60,30,80,1),(32,16,60,30,80,4,True),(20,10,80,20,60,3),(32,32,60,60,80,4),(26,14,70,42,95,2.5)]:
    print(row,*stock(*row))
V,A,Y=stock(32,16,60,30,80,0)
print('bare',V,A,Y)
a,b=14/80,7/80
D=lambda y:3+b*y
C=V-integrate(lambda y:20*D(y),20,60)
print('cut',C,A+800*(1-hypot(1,b))+2*integrate(D,20,60)+20*(D(20)+D(60)),(V*Y-integrate(lambda y:20*y*D(y),20,60))/C,-integrate(lambda y:10*((D(y)+5)**2-25),20,60)/C)
L=80*sqrt(1+a*a+b*b); delta=acos(a*b/(hypot(1,a)*hypot(1,b)))
print('fillet and chamfer',L,delta,V-4*L*(tan(delta/2)-delta/2),V-2*L*sin(delta)*tan(delta/2)**2)
print('mirror hole boss sphere',V*2,V-20*pi,V+48,4*pi*(8000-18**3)/3,4*pi*(400+324))
