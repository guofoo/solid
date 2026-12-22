import os,sys,csv,collections,math,struct,itertools
from pathlib import Path
from math import pi,sqrt,hypot
def raw(p):
 b=open(p,'rb').read()
 n,m,k=struct.unpack_from('<3Q',b)
 v=list(struct.iter_unpack('<ddd',b[24:24+n*24]));f=list(struct.iter_unpack('<III',b[24+n*24:24+n*24+12*m]))
 return v,f
def quad(a,b,c):return (a+4*b+c)/6
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def sub(a,b):return [x-y for x,y in zip(a,b)]
def cross(a,b):return [a[i-2]*b[i-1]-a[i-1]*b[i-2] for i in range(3)]
def skin(file,drift):
 v,f=raw(file);levels=sorted(set(p[2] for p in v));strips=list(zip(levels,levels[1:]));idx={a:i for i,a in enumerate(levels)}
 bands=[[1e10,0,0,0,0] for _ in strips];vol=[];planes=[[] for _ in strips]
 for tri in f:
    a,b,c=[v[i] for i in tri];nx,ny,nz=cross(sub(b,a),sub(c,a))
    vol.append(nz*(a[2]+b[2]+c[2])/6)
    pts=sorted([a,b,c],key=lambda p:p[2]);l,m,h=pts
    if h[2]==l[2]:continue
    den=hypot(nx,ny)
    if den==0:continue
    def at(a,b,z):
        return complex(a[0],a[1])+(complex(b[0],b[1])-complex(a[0],a[1]))*((z-a[2])/(b[2]-a[2]))
    for i in range(idx[l[2]],idx[h[2]]):
        s,e=strips[i];u=bands[i]
        k=hypot(den,nz)
        planes[i].append(((nx*a[0]+ny*a[1]+nz*a[2])/k,-(nx*drift/25+nz)/k))
        u[0]=min(u[0],*((nx*(a[0]-z*drift/25)+ny*a[1]+nz*(a[2]-z))/den for z in [s,e]))
        u[1]=max(u[1],abs(nz)/den)
        for j,z in enumerate([s,(s+e)/2,e]):
            p=at(l,h,z);q=at(l,m,z) if e<=m[2] else at(m,h,z)
            if (q-p).real*ny-(q-p).imag*nx>0:p,q=q,p
            u[2+j]+=(p.conjugate()*q).imag/2
 terms=[(e-s)*quad(*u[2:]) for (s,e),u in zip(strips,bands)]
 tot=math.fsum(terms);assert abs(math.fsum(vol)-tot)<1e-6,(tot,math.fsum(vol))
 def bound(t):
    inner_min=inner_max=0
    for (s,e),(r,l,a,b,c) in zip(strips,bands):
        if e<=t:continue
        start=max(t,s)
        # A ball of radius d about the slice centre lies behind all side
        # planes that could cut the segment from a slice point to its
        # contracted image plus any vector of length <= t.
        radius=1e10
        for (lo,hi),fs in zip(strips,planes):
            left=max(start,lo-t);right=min(e,hi+t)
            if left>right:continue
            radius=min(radius,min(u+v*(left if v>0 else right) for u,v in fs))
        A=2*(a+c-2*b);B=c-a-A
        def area(z):
            w=(z-s)/(e-s)
            return a+w*(B+w*A)
        av=quad(area(start),area((start+e)/2),c)
        mm=min(area(start),c)
        if A>0 and (start-s)/(e-s)<-B/(2*A)<1:mm=min(mm,a-B*B/(4*A))
        inner_max+=(e-start)*(av-mm+max(0,sqrt(max(0,mm))-t*sqrt(pi))**2)
        if radius>0:inner_min+=(e-start)*av*max(0,1-t/radius)**2
    return tot-inner_max,tot-inner_min
 return tot,bound,min(u[0] for u in bands),max(u[1] for u in bands)
def ruled(f,n):
 if f in (2,7):
    ws,hs=([40,30,20,20],[20,20,20,30]) if f==2 else ([40,20,16,12],[20,20,16,12])
    return sum(quad(ws[i]*hs[i],(ws[i]+ws[i+1])*(hs[i]+hs[i+1])/4,ws[i+1]*hs[i+1]) for i in range(n-1))*25/(n-1)
 if f==3:return 7500*(2+math.cos(math.radians(20)))
 r=[10,8,6,5]
 return 25/(n-1)*3*math.sin(pi/3)*sum((r[i]**2+r[i+1]**2+r[i]*r[i+1]*math.cos(.3 if i<2 else 0))/3 for i in range(n-1))
def rect(f,n,lean,t):
 w,h=([40,30,20,20],[20,20,20,30]) if f==2 else ([40,20,16,12],[20,20,16,12])
 dz=25/(n-1);stops=[t,25];edges=[]
 for dims,delta in [(w,lean),(h,0)]:
    for sign in [-1,1]:
        line=[]
        for i in range(n-1):
            m=delta/25+sign*(dims[i+1]-dims[i])/(2*dz)
            b=delta*i/(n-1)+sign*(dims[i]/2-t*hypot(1,m))-m*i*dz
            if line and abs(line[-1][1]-m)<1e-12:continue
            z=(line[-1][2]-b)/(m-line[-1][1]) if line else -1e10
            if t<z<25:stops.append(z)
            line.append((z,m,b))
        edges.append(line)
 def area(z):
    a,b,c,d=[next(m*z+b for q,m,b in line[::-1] if q<=z) for line in edges]
    return (b-a)*(d-c)
 stops=sorted(stops)
 return ruled(f,n)-sum((b-a)*quad(area(a),area((a+b)/2),area(b)) for a,b in zip(stops,stops[1:]))
def rows(label,group):
 return {r[1]:r for r in csv.reader(open(label+'-'+str(group)+'.log'),delimiter='\t') if r and r[0] in ['ROW','ERR']}
if __name__=='__main__':
 out=csv.writer(open('walls.tsv','w'),delimiter='\t')
 out.writerow('name build wall stock hand_ruled integral stockWritten stockStep wallVolume lower upper rectHand written step doubt under_or_over non_increasing written_non_increasing wrong_step error stock_equal stock_over written_equal_stock written_above_stock'.split())
 flags=collections.Counter()
 for label in ['main','head']:
    for f in [2,7,3,11]:
        if not Path(f'{label}-{f}.log').exists():continue
        data=rows(label,f)
        for n,d in itertools.product([2,3,4],[0,10]):
            key=f'E-{f}-{n}-{d}'
            print('BEGIN',label,key,flush=True)
            if key not in data:continue
            stock=float(data[key][4]);stock_hand=ruled(f,n)
            integral,bound,r,lip=skin(label+'-'+key+'.raw',d)
            print(key,stock,stock_hand,integral,r,lip)
            prev=wprev=0
            for j in range(2,32):
                t=j/10;lo,hi=bound(t)
                h=rect(f,n,d,t) if label=='head' and f in [2,7] else None
                a=data.get(f'{key}-{j}')
                if not a:continue
                row=[key,label,t,stock,stock_hand,integral,round(float(data[key][7]),3),data[key][8]]
                if a[0]=='ERR':
                    flags[label,'refused']+=1
                    out.writerow(row+['',lo,hi,h]+['']*7+[a[3]]+['']*4);continue
                v=float(a[4]);w=round(float(a[7]),3);step=float(a[8])
                fail=[v<lo-.001 or v>hi+.001,v<=prev,w<=wprev,abs(h-w)>step+1e-7 if h is not None else w+step<lo or w-step>hi]
                for name,val in zip(['bounds','nongrow','flatWritten','step','stock','writtenStock','over','writtenOver','ok'],fail+[abs(v-stock)<1e-6,w==row[6],v>stock+1e-6,w>stock,True]):
                    if val:flags[label,name]+=1
                out.writerow(row+[v,lo,hi,h,w,step,a[6],*fail,'',abs(v-stock)<1e-6,v>stock+1e-6,w==row[6],w>row[6]])
                prev=v;wprev=w
 print(flags)
