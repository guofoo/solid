"""Rank of the geometric equal-radius and tangent equations at two joined quarter arcs."""
from math import hypot
# A, join, B, centre of first, centre of second.
x=[10.,0.,0.,10.,-10.,0.,0.,0.,0.,0.]
dot=lambda u,v:sum(a*b for a,b in zip(u,v))
def eq(x):
    a,p,b,c,d=[x[i:i+2] for i in range(0,10,2)]
    sub=lambda u,v:[q-r for q,r in zip(u,v)]
    ac,pc,pd,bd=sub(a,c),sub(p,c),sub(p,d),sub(b,d)
    return [dot(ac,ac)-dot(pc,pc),dot(pd,pd)-dot(bd,bd),pc[0]*pd[1]-pc[1]*pd[0]]
# All three are quadratic, so a symmetric difference gives the exact linear derivative.
rows=[[] for _ in range(3)]
for i in range(10):
    plus=x[:];minus=x[:];plus[i]+=1.;minus[i]-=1.
    for r,a,b in zip(rows,eq(plus),eq(minus)):r.append((a-b)/2)
print('Jacobian',rows)
rank=0
for j in range(10):
    pivot=next((k for k in range(rank,3) if abs(rows[k][j])>1e-10),None)
    if pivot is None:continue
    rows[rank],rows[pivot]=rows[pivot],rows[rank]
    for k in range(rank+1,3):
        f=rows[k][j]/rows[rank][j];rows[k]=[a-f*b for a,b in zip(rows[k],rows[rank])]
    rank+=1
assert rank==3
print('10 coordinates, 3 independent equations, 7 freedoms')

