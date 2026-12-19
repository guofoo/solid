from math import *
from pathlib import Path
import os,json
p=Path(os.environ['REVIEW']);old=Path(os.environ['RECORDS'])
with open(p/'sizes-check.tsv','w') as out:
 for l in open(old/'sizes.tsv'):
  if '\tDIFF\t' not in l:continue
  f,i,_,_,before,after,err=l.strip().split('\t')
  items=json.load(open(f))['items']
  if int(i)==2:
   at=[pt['at'] for pt in items[0]['sketch']['points']]
   truth=[2*dist(at[0],at[2])]*2+[10]
  elif 'ball-bore' in f:truth=[24,2*sqrt(128),24]
  elif 'torus-plane' in f:truth=[3,6,2*sqrt(15**2-12**2)]
  elif int(i)==3:
   a,b,c,d,o=[pt['at'] for pt in items[0]['sketch']['points']]
   truth=[d[0]-a[0]+a[1]+3,d[1]+3,6]
  elif int(i)==4:truth=[85,10,144+116.95+3]
  else:truth=[40,20,20]
  miss=lambda s:[round(abs(float(v)-t),8) for v,t in zip(s.split(' x '),truth)]
  print(f,i,truth,before,after,miss(before),miss(after),err,sep='\t',file=out)
def volume(t):
 a,b=7/40,3.5/40
 A=lambda y:4*(8+a*y-t*hypot(1,a))*(4+b*y-t*hypot(1,b))
 return (40-t)*(A(t)+4*A(20+t/2)+A(40))/6
v=8*(volume(0)-volume(2));print('Double',v,40096.7561378112-v,40096.756-v)
r=2.5;h=pi/4096
bore=8*r*r*h*sum(cos((j+.5)*h)**2*sqrt(196-r*r*sin((j+.5)*h)**2) for j in range(2048))
v=pi*(196*35+100*25-10+1/3)-2*bore
print('shaft',v,'misses',abs(28300-v),abs(28000-v))
