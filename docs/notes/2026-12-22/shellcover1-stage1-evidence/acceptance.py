from analyse import *
from comparisons import join
mode,path=sys.argv[1:]
rows=join() if path=='base' else load(path)
if mode=="local":
 checks=[('post','lo','2','3582579','0'),('post','lo','2','10000000','0'),('small','hi','1','10000000','0'),('big','hi','8','0','-50000000'),('post','lo','0.5','10000000','0')]
 def ok(k,r):
  if blocked(r)!='clear':return False
  v,a,_=hand(k[0],k[1],float(k[2]))
  return abs(float(r[3])-v)<=float(r[4]) and abs(float(r[5])-a)<=float(r[6])
else:
 checks=[k for k,r in join().items() if blocked(r)=='shut']
 def ok(k,r):return r[0]=="refused" and "still covered" in r[1]
bad=[k for k in checks if not ok(k,rows[k])]
print("checks",len(checks),"failed",len(bad),bad[:5])
assert not bad
