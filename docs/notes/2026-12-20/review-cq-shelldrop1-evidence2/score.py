import os,math,csv
from pathlib import Path
from collections import Counter
D=Path(os.environ['D']);pi=math.pi
def save(name,head,data):
 with (D/(name+'.tsv')).open('w') as f:
  w=csv.writer(f,delimiter='\t',lineterminator='\n')
  w.writerow(head.split()); w.writerows(data)
def plate(x):
 # sum of deck, integral of the root profile by circular arc angle, barrel, frustum
 def part(u):
  holes=2 if x==0 else 1
  a=(100-2*u)*(60-2*u)-3*(1-pi/4)*(5-u)**2-holes*pi*(3+u)**2
  per=2*(160-4*u)-3*(2-pi/2)*(5-u)+2*holes*pi*(3+u)
  R=12-u;B=3+u; leg=1.5-(2-math.sqrt(2))*u
  h=17-u-leg
  # y=13-B sin(a), r=15-B cos(a)
  N=4096
  vals=[(math.cos((i+.5)*pi/2/N),pi/2/N) for i in range(N)]
  root=sum(pi*(15-B*c)**2*B*c*da for c,da in vals)
  torus=sum(2*pi*(15-B*c)*B*da for c,da in vals)
  vol=a*(10-u)+root+pi*R**2*h+pi*leg*(R**2-R*leg+leg**2/3)
  ar=a-225*pi+per*(10-u)+torus+2*pi*R*h+pi*math.sqrt(2)*leg*(2*R-leg)+pi*(R-leg)**2
  return vol,ar,a
 v,a,s=part(0);w,b,t=part(2)
 return v-w,a+b+s-t
def hand(key):
 if key.startswith('plate'):return plate(float(key.split('_')[1]))[0]
 k,c,t,n=key.split('_');c=float(c);t=float(t);n=int(n)
 def vol(u):
  b=max(0,c-(2-math.sqrt(2))*u)
  f=max(0,c-u)
  if k.startswith('cyl'):
   r=30-u;h=60-max(2-n,0)*u
   if k=='cylbev':
    if n>=2:b=c+(math.sqrt(2)-1)*u
    v=pi*(r*r*h-b*b*(r-b/3))
   else:
    base=r-f
    cut=pi*f*(r*r-base*base-pi/2*base*f-2*f*f/3)
    v=pi*r*r*h-cut-(pi*u*(r*r-base*base) if n>=2 else 0.)
   return v/(2 if n==3 else 1)
  a=(80-(2-(n==3))*u)*(60-2*u)
  if k=='concave':a+=-1200+(1-pi/4)*(c+u)**2
  elif k=='boxbev':a-=b*b/2
  else:a-=(1-pi/4)*f*f
  return a*(40-max(0,2-n)*u)
 return vol(0)-vol(t)
def load(name):
 res={}
 for line in (D/(name+'_F.log')).read_text().splitlines():
  r=line.split('\t')
  if r[0]=='ERR':res[r[1]]=['refused','-','-','-','-',r[-1],0,0]
  if r[0]!='FROW':continue
  _,k,exact,v,a,shown,step,gap,txt,why,u,s=r
  h=hand(k)
  status='right' if abs(float(shown)-h)<=float(step)+1e-7 else 'wrong'
  res[k]=[status,'exact' if exact=='true' else 'triangles',v,a,gap,txt+' '+why,int(u),int(s)]
 return res
if __name__=='__main__':
 print(plate(0),plate(-8))
 a,b=load('main'),load('trial')
 data=[[key,hand(key),*a[key],*b[key]] for key in a if key in b]
 save('F','case hand main route volume area bevel_gap words user_us sys_us trial route2 volume2 area2 bevel_gap2 words2 user2_us sys2_us',data)
 print(len(data),Counter((r[2],r[10]) for r in data))
 for r in data:
  if r[2]!=r[10] or r[3:8]!=r[11:16] or r[10]!='right':print(r[0],round(r[1],6),*r[2:5],*r[10:13],r[15][:135])
 for m in (a,b):
  print('CPU first 50', [sum(v[i] for v in list(m.values())[:50])/1e6 for i in (6,7)])
