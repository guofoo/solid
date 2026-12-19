from tab import E,step
from math import *
for n,target in [('fillet-small',10895.396299578013),('chamfer-large',10888.945189900347),('chamfer-side',10886.893046673818),('pair',10873.375437804027),('together',10126.348200118877)]:
 x=E['mesh-B'+n];val=float(x[5]);delta=abs(val-target)
 st=step(delta+float(x[6]));print(n,delta,st,round(val/st)*st)
print('changed size',10876.037599846322-10875.444088659111)
