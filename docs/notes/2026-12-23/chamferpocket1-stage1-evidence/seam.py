from collections import Counter
import sys
for f in sys.argv[1:]:
 print(f)
 for prec in [6,8,10,12]:
  E=Counter()
  for line in open(f):
   xs=[round(float(x),prec) for x in line.split()[1:]]
   t=[tuple(xs[i:i+3]) for i in (0,3,6)]
   E.update(tuple(sorted((p,q))) for p,q in zip(t,t[1:]+t[:1]))
  bad=[(e,n) for e,n in E.items() if n!=2]
  print(prec,len(bad),bad[:5])
