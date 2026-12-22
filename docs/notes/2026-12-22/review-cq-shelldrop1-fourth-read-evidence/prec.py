import math,ast,csv,os
from fractions import Fraction as F
from pathlib import Path
d=Path(os.environ['D'])
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def sub(a,b):return [x-y for x,y in zip(a,b)]
def cross(a,b):return [a[i-2]*b[i-1]-a[i-1]*b[i-2] for i in range(3)]
rows=[]
for l in (d/'precision.log').read_text().splitlines():
 if not l.startswith('PREC'):continue
 _,s,j,i,m,k,R,D,A=l.split("\t")
 r=list(map(lambda a:F(float(a)),ast.literal_eval(R)))
 o,x,y,p,n=[r[i:i+3] for i in range(0,15,3)]
 z=cross(x,y);zz=dot(z,z)
 dist=math.sqrt(float(dot(sub(p,o),z)**2/zz))
 # euclidean difference to z/sqrt(zz) via exact orthogonal part and rationalized parallel part
 nz=dot(n,z);tan=cross(n,z)
 dn=math.hypot(math.sqrt(float(dot(tan,tan)/zz)),float(nz*nz-zz)/(math.sqrt(float(zz))*(float(nz)+math.sqrt(float(zz)))))
 rows.append([s,j,i,m,k,dist,float(D),dn,float(A),dist/float(D),dn/float(A)])
with (d/'precision.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t');w.writerow('place axis rotation translation station distance boundD normal boundN ratioD ratioN'.split());w.writerows(rows)
print(len(rows),max(rows,key=lambda r:r[-2]),max(rows,key=lambda r:r[-1]))
