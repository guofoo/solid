from check import *
from collections import Counter
a,b=(data(i+'-'+sys.argv[1]) for i in ('base','trial'))
print(len(a),len(b))
out=Counter()
for k,y in b.items():
 x=a[k];h=x[0]
 if len(y)<2 or len(x)<2:continue
 out['correctbase']+=x[1]==h;out['correcttrial']+=y[1]==h
 out['equal']+=x[1]==y[1]
 if y[1]!=h and y[1]!=x[1]:
  out['worse']+=x[1]==h
  if x[1]==h or sys.argv[1]=='slivers':print(k,h,x[1],y[1])
print(out)
