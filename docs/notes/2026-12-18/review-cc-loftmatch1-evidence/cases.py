import math,cmath,os
def poly(w,h,a=0,x=0,y=0,n=4):
    p=[complex(i*w/2,j*h/2) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]] if n==4 else [w/2*cmath.exp(2j*math.pi*i/n) for i in range(n)]
    return [v*cmath.exp(1j*math.radians(a))+complex(x,y) for v in p]
def area(p):
    return sum((a.conjugate()*b).imag for a,b in zip(p,p[1:]+p[:1]))/2
def between(p,q,z):
    # maximise real part of complex correlation of centred corners, then imaginary
    c=[v-sum(p)/len(p) for v in p]
    d=[v-sum(q)/len(q) for v in q]
    dot=[sum(x.conjugate()*y for x,y in zip(c,d[k:]+d[:k])) for k in range(len(c))]
    k=max([k for k,v in enumerate(dot) if max(a.real for a in dot)-v.real<=5e-10*sum(abs(a)**2 for a in c+d)],key=lambda k:dot[k].imag)
    r=q[k:]+q[:k]
    return z*(area(p)+area(q)+area([x+y for x,y in zip(p,r)]))/6,k
f=open('cases','w')
def emit(name,ps,height=25,variant='path'):
    answers=[between(p,q,height/(len(ps)-1)) for p,q in zip(ps,ps[1:])]
    hand=sum(v for v,k in answers)
    if name.startswith('fifth'):
        ps[0].insert(1,complex(0,-15-float(name[5:])))
    print(name,hand,','.join(str(k) for v,k in answers),variant,height,len(ps),*(str(len(p))+' '+' '.join(f'{a.real} {a.imag}' for a in p) for p in ps),file=f)
square=poly(30,30)
for w,h in [(30,30),(40,20)]:
 for x,y in [(0,0),(8,5)]:
    for a in [1e-9,1e-5,1,10,20,30,44,45,46,60,89,90,180,45-1e-7,45-1e-8,45+1e-8,45+1e-7]:
        emit(f'R{w}_{x}_{a}',[poly(w,h),poly(w,h,a,x,y)])
for a in [1e-9,1e-7,1e-5,1e-3]:
    emit(f'CA{a}',[poly(32,16),poly(60,30,a)],80)
for x in [0,8]:
 for w,h in [(40,20),(100,4),(2,2),(4,100),(20,20),(1,80),(80,1)]:
    for u,v in [(20,20),(2,2),(100,4),(4,100),(20,40),(80,1),(1,80)]:
        emit(f'P{w}x{h}_{u}x{v}_{x}',[poly(w,h),poly(u,v,0,x,x/2)],20 if w==100 else 25,'rect')
for a in [1e-12,1e-8,1e-4]:
    emit(f'fifth{a}',[square.copy(),poly(30,30,20)])
for z in [1,0.1,25]:
    emit('steep'+str(z),[square,poly(30,30,44)],z)
for n in [5,6]:
    emit(f'poly{n}',[poly(30,30,0,0,0,n),poly(30,30,30,0,0,n)])
for v in ['cw','flip']:
    emit(v,[square,poly(30,30,20)],25,v)
for i in [3,4]:
    emit(f'multi{i}',[poly(30,30,a) for a in [0,10,20,65][:i]])
emit('threeRect',[poly(40,20),poly(20,20),poly(20,40)],25,'rect')
emit('threeSq',[poly(20,20),poly(14,14),poly(10,10)],40,'rect')
emit('mixed',[square,square,poly(30,30,20),poly(30,30,40)],75,'mixed')
emit('circles',[square,poly(20,20),square],40,'circle')
emit('turnedRect',[poly(40,20),poly(20,20,15)])
emit('tiny',[poly(100,4),poly(2,2,1e-7)],20)
