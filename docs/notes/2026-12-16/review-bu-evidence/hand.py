import math,json,os,re,collections
from pathlib import Path
from math import pi,sqrt,sin,cos
p=Path(os.environ['REVIEW'])
def hand(typ,k,op):
 R=typ in ['round','sweepR','revolve','bar','twinR']
 w,h,d=(16,24,16) if R else (20,24,12)
 cross=pi*64 if R else 240
 per=16*pi if R else 64
 v=cross*h;a=2*cross+h*per;mx=my=mz=0.;my=12*v
 def remove(vol,y,z=0,x=0):
  nonlocal v,my,mz,mx
  v-=vol;my-=vol*y;mz-=vol*z;mx-=vol*x
 if op=='angle':
  r=10+24*sqrt(3)
  w=2*r;v=(20+w)*12*12
  my=v*8*(20+2*w)/(20+w)
  a=2*(20+w)*12+12*(20+w+96)
  acute=typ=='W30';s=-1 if acute else 1
  if not acute:my=24*v-my
  remove(3,24-1/6,0,(r if acute else 10)+(-1+s*sqrt(3)/2)/3)
  a-=.5+12*(2-sqrt(2+s*sqrt(3)))
  if acute:w-=sqrt(3)/2
  mz=v*6
 if op.startswith('shell'):
  inner=49*pi if R else 180;side=14*pi if R else 56
  remove(inner*23,12.5);a+=side*23
  if typ in ['drilled','slot']:
   i,o,per1,per2=(2.25*pi,6.25*pi,3*pi,5*pi) if typ=='drilled' else (9,25,12,20)
   remove(i*24,12);remove(-o*23,12.5);a+=per1*24+per2*23-2*i
 if op in ['fil','far','turned','turnedlin','mirkeep','mirmove','copy','filcirc','lin3','lin40','second','filhole','trip','tool','filcut','filunion','tiny','big','ch','chlin']:
  r={'tiny':.02,'big':7.5 if R else 11.5,'ch':1.,'chlin':1.}.get(op,1.5)
  bevel=op in ['tiny','big','ch','chlin']
  loss=r*r*(.5 if bevel else 1-pi/4)
  off=r/3 if bevel else r*(.5-pi/4+1/3)/(1-pi/4)
  if R:
   # Pappus for a removed meridian. Integral of distances to both edges over the removed corner.
   q=r**4*(1/24 if bevel else .25-pi/4+2/3-1/8)
   cut=2*pi*(8-off)*loss
   y=24-(8*loss*off-q)/((8-off)*loss);z=0
   surface=pi*(8**2-(8-r)**2)+2*pi*8*r-2*pi*(sqrt(2)*r*(8-r/2) if bevel else r*((8-r)*pi/2+r))
  else:
   cut=w*loss;y=24-off;z=6-off
   surface=2*loss+w*r*(2-(sqrt(2) if bevel else pi/2))
  remove(cut,y,z);a-=surface
  if op=='second':remove(cut,24-y,-z);a-=surface
 if op in ['hole','filhole','trip','filcut','cut']:
  area,peri=(4*pi,4*pi) if op not in ['filcut','cut'] else (16,16)
  remove(area*24,12);a+=peri*24-2*area
 if op in ['union','filunion']:
  remove(-96,12);h=30;a+=96
 if op=='tool':
  v=27000-v;a+=5400;w=h=d=30;my=27000*12-my;mx=-mx;mz=-mz
 x,y,z=mx/v,my/v,mz/v
 if op in ['far','turned','turnedlin']:
  x=10000/k
  if op!='far':
   c=cos(math.radians(37));s=sin(math.radians(37))
   x+=z*s;z*=c
   if op=='turnedlin' and not R:w,d=c*w+s*d,c*d+s*w
 if op in ['lin','lin3','lin40','turnedlin','chlin','trip','pattern2','copy']:
  n=40 if op=='lin40' else 3
  x+=16*(n-1);w+=(n-1)*32
  if op=='copy':
   y=(my+48*cross*24/2)/(v+48*cross);z=mz/(v+48*cross);v+=48*cross;a+=2*(2*cross+per*24)
  else:v*=n;a*=n
  if op=='pattern2':h+=32;y+=16;v*=2;a*=2
 if op in ['filcirc','circ']:x=32;z=0;w+=64;d=w;v*=4;a*=4
 if op in ['mirkeep','mir']:w+=32;x=16;v*=2;a*=2
 if op=='mirmove':x=32
 return [w*k,h*k,d*k,v*k**3,v*k**3/1000,a*k*k,x*k,y*k,z*k]
def parse(t):
 def numbers(s):return re.findall(r'(?<![a-z])[-+]?\b\d+(?:\.\d+)?|unavailable',s)
 meas=numbers(t.get('measure',''));mass=numbers(t.get('body_mass',''));note=numbers(t.get('mass_note',''))
 if len(meas)!=4:return []
 return meas+(mass or ['unavailable'])+note
def step(s):
 if '.' in s:return 10**(-len(s.split('.')[1]))
 if s=='0':return None
 return 10**(len(s)-len(s.rstrip('0')))
def rows(*files):
 for f in files:
  for line in open(p/(f+'.out')):
   if not line.startswith(('h:','b:')):continue
   tag,t=line.split(' ',1);name=tag.split(':')[2]
   if '-' not in name:continue
   typ,k,op=name.split('-',2)
   t=json.loads(t)
   yield tag,name,typ,float(k),op.split('@')[0],t
if __name__=='__main__':
 out=open(p/'window-misses.tsv','w');issues=open(p/'outside','w');counts=collections.Counter()
 for tag,name,typ,k,op,t in rows('smoke','headwindows','wedge'):
  if typ in ['30','150']: continue
  ref=hand(typ,k,op)
  if ' kg' in t.get('body_mass',''):ref[4]/=1000
  got=parse(t);exact='about' not in t.get('measure','')
  if not got or (t.get('build_state') and 'approximate:' not in t['build_state']):
   print(tag,'check',t.get('build_state'),file=issues);counts['other']+=1;continue
  counts['E' if exact else 'A']+=1
  for j,(s,r) in enumerate(zip(got,ref)):
   if s=='unavailable':continue
   u=.001 if exact else step(s)
   diff=abs(float(s)-r)
   print(tag,'XYZVMAxyz'[j],s,r,diff,u,diff/u if u else '?',sep='\t',file=out)
   if u and diff>u+1e-6:print(tag,'XYZVMAxyz'[j],s,r,diff/u,file=issues)
 print(counts)
