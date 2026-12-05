from math import pi,acos,sqrt
def integ(a,b,func,n=100000):
    return sum(func(a+(b-a)*(i+.5)/n) for i in range(n))*(b-a)/n
def check(name,v,ind):
    assert abs(v-ind)<.001,(name,v,ind)
    print(f'{name:<27} {v:.9f}  independent {ind:.9f}')
def bushing():
    R=30;r=18;b=6
    ann=lambda outer,inner:pi*(outer**2-inner**2)
    base=ann(R,b)*6+ann(r,b)*18
    groove=4*ann(18,15)
    cap=6*(R*R*acos(21/R)-21*sqrt(R*R-21*21))
    cap2=6*integ(21,R,lambda x:2*sqrt(R*R-x*x))
    independent=pi*(R*R*6+r*r*18-b*b*24)
    for name,v,i in [('bushing turned',base,independent),('O-ring groove',base-groove,independent-2*pi*16.5*(3*4)),('flange notched',base-groove-cap,independent-2*pi*16.5*12-cap2)]:
        check(name,v,i)
    for n in (1,3):
        check(f'bolt holes {n}',base-groove-cap-n*6*pi*2**2,independent-2*pi*16.5*12-cap2-n*6*4*pi)
def block():
    stock=80*40*60
    r=5;inter=16*r**3/3
    inter2=integ(-r,r,lambda y:4*(r*r-y*y))
    a=stock-80*pi*r*r;b=a-60*pi*r*r+inter
    for name,v,iv in [('block',stock,192000),('X bore',a,192000-2000*pi),('Z bore',b,192000-3500*pi+inter2),('pocket',b-1100,192000-3500*pi+inter2-1100),('first row hole',b-1100-32*pi,190900-3532*pi+inter2),('full row',b-1100-3*32*pi,190900-3596*pi+inter2)]:check(name,v,iv)
def lever():
    w=80*6*24
    for n in (0,1,2):check(f'web plus {n} bosses',w+n*pi*8**2*8,11520+512*pi*n)
    a=w+1024*pi
    for n in (1,2):check(f'lever through holes {n}',a-n*pi*2**2*14,11520+(1024-56*n)*pi)
    a-=112*pi
    fillet=80*(4-pi)
    for n in (1,2):check(f'lever filleted edges {n}',a-n*fillet,11520-320*n+(912+80*n)*pi)
if __name__=='__main__':bushing();block();lever()

