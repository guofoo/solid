import os,sys,csv,math,re,collections
from pathlib import Path
from math import pi,sqrt,hypot
from hand import hand
os.chdir(Path(__file__).parent)
def simp(f,a,b):return (b-a)*(f(a)+4*f((a+b)/2)+f(b))/6
def facts(key):
 r=key.split();k=r[0]
 if k=='cyl':
  x,y,z,t=map(float,r[2:])
  def body(u):
   R=14-u;h=24-u;c=max(0,2+(sqrt(2)-2)*u);b=R-c
   area=lambda s:pi*(R-max(0,s-h+c))**2
   def integral(f):return simp(f,0,h-c)+simp(f,h-c,h)
   return integral(area),pi*(2*R*(h-c)+sqrt(2)*(R*R-b*b)+R*R+b*b),integral(lambda s:s*area(s))
  v,a,m=body(0);i,j,n=body(t)
  return [v-i,a+j-2*pi*(14-t)**2,x,y,z+(m-n)/(v-i)]
 if k in ['loft','sweep','draft']:
  s,x,t,l,w,h=map(float,r[2:]) if k=='loft' else (1,0,float(r[2]),0,14 if k=='draft' else 16,6 if k=='draft' else 8)
  p=(w-16)/80;q=(h-8)/80
  def body(u):
   X=lambda y:8+p*y-u*hypot(1,p);Z=lambda y:4+q*y-u*hypot(1,q)
   A=lambda y:4*X(y)*Z(y)
   return simp(A,u,40),2*(40-u)*((X(u)+X(40))*hypot(1,q)+(Z(u)+Z(40))*hypot(1,p))+A(u),A(40),simp(lambda y:y*A(y),u,40)
  v,a,b,m=body(0);i,j,c,n=body(t);mid=(m-n)*s/(v-i)
  return [(v-i)*s**3,(a+j+b-c)*s**2,x,0 if k=='draft' else mid,mid if k=='draft' else 0]
 if k=='grid':
  _,name,o,t,x,y=r
  return list(hand(name,o,float(t))[:2])
 return []
def step(e):return max(.001,10**math.ceil(math.log10(2*e))) if e>0 else .001
def load(name):
 data=[]; meta={}
 for line in open(name+'.log'):
  a=line.rstrip('\n').split('\t')
  if a[0]=='CASE':
   key=a[1];m=collections.defaultdict(list);kind='';attempt=[]
  if a[0]=='MODE erosion':kind='erosion'
  if a[0]=='MODE mitres':kind='mitres'
  if a[0]=='EXACT':m['kernel'].append('/'.join(a[1:]))
  if a[0]=='DIAG':
   if a[1] in ['tool','stock']:
    for p,v in zip(['N','Closed','CapN','CapArea','Past','Width','Signed','Unpaired','Longest'],a[2:]):m[a[1]+p].append(v)
   else:
    m['route'].append(kind if a[1]=='diff' and kind else a[1])
    for p,v in zip(['N','Closed','CapN','CapArea','Past','Width','Signed','Unpaired','Longest'],a[2:]):m['out'+p].append(v)
    kind=''
  if a[0]!='OUT':continue
  f=facts(key)
  row=dict(key=key,state=a[1],cpu=float(a[2]),words=a[-1])
  row.update({k:','.join(v) for k,v in m.items()})
  for p,v in zip('VAxyz',f):row['hand'+p]=v
  if a[1]!='refused':
   for p,v in zip('count rawV rawA V dV A dA x y z rawY dc'.split(),a[3:-1]):row[p]=float(v)
   outside='';bad=''
   for p,v in zip('VAxyz',f):
    err=row['d'+(p if p in 'VA' else 'c')]
    if abs(row[p]-v)>err+1e-8:outside+=p
    b=step(err)
    if abs(round(row[p]/b)*b-v)>b+1e-8:bad+=p
    row['step'+p]=b
   row.update(outside=outside,wrongStep=bad)
  data.append(row)
 return data
def write(n,rows):
 fields=list(dict.fromkeys(k for r in rows for k in r))
 with open(n+'.tsv','w') as f:
  w=csv.DictWriter(f,fields,delimiter='\t');w.writeheader();w.writerows(rows)
def report(n,rows):
 write(n,rows)
 print(n,len(rows),round(sum(r['cpu'] for r in rows),3),collections.Counter((r['key'].split()[1] if r['key'].startswith(('loft ','cyl ')) else '-',r['state'],r['words'][:15] if r['state']=='refused' else '',r.get('outside'),r.get('wrongStep')) for r in rows))
 for r in [r for r in rows if r.get('wrongStep') or r.get('outside')][:3]:print(r['key'],[r[k] for k in ['V','dV','handV','A','dA','handA']])
if __name__=='__main__':
 for n in sys.argv[1:]:report(n,load(n))
