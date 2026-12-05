from design import *
from skew import show
from math import asin,sqrt,pi
def primitive(t,r):
    t=max(-r,min(t,r));return t*sqrt(max(0,r*r-t*t))+r*r*asin(t/r)
def area(centres,r,xlo,xhi):
    cs=sorted(centres);a=0.
    for i,c in enumerate(cs):
        lo=max(xlo,c-r,(c+cs[i-1])/2 if i else xlo);hi=min(xhi,c+r,(c+cs[i+1])/2 if i+1<len(cs) else xhi)
        if hi>lo:a+=primitive(hi-c,r)-primitive(lo-c,r)
    return a
def run(r,dx,count,first,length):
    t=f'row-{r:g}-{dx:g}-{count}-{first:g}-{length:g}';x=80.;y=20.;z=40.;cs=[first+i*dx for i in range(count)]
    step=lambda n:area(cs[:n],r,-40,40)
    increments=[length*(step(i+1)-step(i)) for i in range(count)]
    want=x*y*z-length*step(count);hits=sum(v>=.0005 for v in increments)
    tag=t;p=fixture(t,[box(1,'Plate',x,y,z,(0,0,0)),hole(2,1,(first,10,0),2*r,length),item(3,'Row',pattern=dict(source=2,type='linear',axis='x',spacing=dx,count=count,whole_body=False))])
    with opened(p,t) as w:
        v,approx,st=show(w,'Row');bs=[b for b in w.buttons() if b=='Row' or b.startswith('Row (')];u=w.texts('copies cut','nothing','volume')
        if v=='failed' or any('(failed)' in b for b in bs):
            actual='failed';v2=show(w,'Hole 1')[0];correct=(hits<=1 and abs(float(v2)-want)<.02) if v2!='failed' else False
        else:
            actual=v;stepw=1 if '.' not in v else 10**(-len(v.split('.')[1]));correct=abs(float(v)-want)<=stepw+1e-6
        if hits>1 and hits<count:correct &= any(str(hits)+' of '+str(count)+' cut' in b for b in bs)
        print('ROWCASE',t,'matches',correct,'actual',actual,'approx',approx,'expected',round(want,8),'expected positions',hits,'row',bs,'increments',*[round(v,6) for v in increments],'status',st)
        if not correct:print('WHY',t,u);snapframe(w,t)
        saved(w)
if __name__=='__main__':
    for n in (3,5,8):
        for dx in (.25,1.,4.25,7.8,10.5,13.99,14.,14.01,18.25,23.5):
            wrap(run,7.,dx,n,-24.,7.)
    for dx in (.009,.09,.9,3.9,8.49,8.5,8.51,10.):
        for first in (4.,28.):
            wrap(run,4.25,dx,4,first,20.)

