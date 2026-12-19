import math,csv,cmath,itertools,collections
def area(p):
 return sum((a.conjugate()*b).imag for a,b in zip(p,p[1:]+p[:1]))/2
def centred(p):
 c=sum((a+b)*(a.conjugate()*b).imag for a,b in zip(p,p[1:]+p[:1]))/(6*area(p))
 p=[a-c for a in p]
 i=next(i for i,(a,b) in enumerate(zip(p,p[1:]+p[:1])) if a.imag<=0<b.imag)
 a,b=p[i],p[(i+1)%len(p)]
 seam=a-a.imag/(b-a).imag*(b-a)
 return [seam]+p[i+1:]+p[:i+1]+[seam]
def perimeter(p):
 p=centred(p)
 t=[0]+list(itertools.accumulate(abs(a-b) for a,b in zip(p,p[1:])))
 def at(u):
    x=u*t[-1]
    for l,r,a,b in zip(t,t[1:],p,p[1:]):
        if x<=r and r>l:return a+(b-a)*((x-l)/(r-l))
    return p[0]
 return at,[a/t[-1] for a in t]
def old(p,q,h):
 a,x=perimeter(p);b,y=perimeter(q)
 return h/6*(area(p)+area(q)+area([a(t)+b(t) for t in sorted(x+y)]))
def roundshown(s):
 return round(float(s),3)
def read(v):
 return {(a[1],a[2]):a for a in csv.reader(open(v+'.log'),delimiter='\t') if a and a[0]=='ROW'}
A=read('main');B=read('branch')
out=open('measure.tsv','w')
print('case','hand','shift','pass','mainMesh','mainWritten','mainStep','mainHolds','newMesh','newWritten','newStep','newHolds','mainDoubtHolds','newDoubtHolds',sep='\t',file=out)
summary=collections.Counter()
for line in open('cases'):
 tag,vol,k,v,h,n,*rest=line.split()
 ps=[];vol=float(vol)
 for j in range(int(n)):
    count=int(rest.pop(0))
    ps.append([complex(float(rest.pop(0)),float(rest.pop(0))) for _ in range(count)])
 if tag.startswith('fifth'):
    actual=old(*ps,25)
    print('fifth',tag,actual)
    if tag!='fifth1e-12':vol=actual
 if tag=='circles':vol=40*math.pi*(225+150+100)/3
 if tag=='mixed':
    c=[14*cmath.exp(2j*math.pi*i/8192) for i in range(8192)]
    vol=old(ps[0],c,25)+old(c,ps[2],25)+7500*(2+math.cos(math.radians(20)))
 if tag in ['R30_0_45.0000001','R30_0_44.9999999','R30_0_45.00000001','R30_0_45']:
    p=centred(ps[1]);a,b,r=p[0],p[1],p[-2]
    print(tag,'seam',a,'next',b,'last',r,'near',min(abs(a-b),abs(a-r)),'sine',((b-a).conjugate()*(a-r)).imag/(abs(a-b)*abs(a-r)) if a!=b and a!=r else 0)
 for step in ['preview','final']:
    a,b=A[tag,step],B[tag,step]
    def data(f):
        return [float(f[4]),roundshown(f[7]),float(f[8]),abs(roundshown(f[7])-vol)<=float(f[8])+1e-8]
    def doubt(f):return abs(float(f[5])-vol)<=float(f[6])+1e-8
    print(tag,round(vol,7),k,step,*data(a),*data(b),doubt(a),doubt(b),file=out,sep='\t')
    summary[step,data(a)[-1],data(b)[-1]]+=1
    if step=='final' and not data(b)[-1]:print('bad',tag,vol,data(a),data(b))
    if tag.startswith('P') and step=='final' and (b[3]!='true' or abs(float(b[4])-float(B[tag,'preview'][4]))>1e-6):print('parallel',tag,b[3],b[4],B[tag,'preview'][4])
print(summary)
print('shell',15000-18*24*(29.6-2*math.sqrt(1.16)))
print('union cut pattern mirror',*[7500*(2+math.cos(math.radians(20)))*s+u for s,u in [(1,8),(1,-100),(2,0),(1,0)]])
