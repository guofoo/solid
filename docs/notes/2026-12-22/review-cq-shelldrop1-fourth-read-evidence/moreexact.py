from fractions import Fraction as R
from summary import *
def mix(a,b,t):return [(1-t)*p+t*q for p,q in zip(a,b)]
def pair(row,t):
 while len(row)>2: row=[mix(a,b,t) for a,b in zip(row,row[1:])]
 return mix(*row,t),minus(row[1],row[0])
def minus(a,b):return [x-y for x,y in zip(a,b)]
def cross(a,b):return [a[i-2]*b[i-1]-a[i-1]*b[i-2] for i in range(3)]
def sq(x):return sum(y*y for y in x)
def calc(row,u,v):
 m=int(row[2]); span=int(4*u);t=4*u-span
 pts=[[R(x) for x in p] for p in ast.literal_eval(row[-1])]
 A=[pts[j*m:j*m+m] for j in range(span*2,span*2+3)]
 q,dv=pair([pair(list(line),t)[0] for line in zip(*A)],v)
 p,du=pair([pair(line,v)[0] for line in A],t)
 assert q==p
 loc=[a/p[3] for a in p[:3]]
 def tangent(t):return minus(t[:3],[l*t[-1] for l in loc])
 return loc,cross(tangent(du),tangent(dv))
sets={};result=[]
for l in (D/'more_after.log').read_text().splitlines():
 t=l.split(' ... ')[-1]
 if t.startswith('BEGIN '):k=t.split()[1];sets[k]=[]
 if t.startswith('NET\t'):sets[k].append(t.split('\t')[1:])
for rec in csv.DictReader(open(D/'moreinterior.tsv'),delimiter='\t'):
 k=rec['key'];a,b=sets[k]
 u,v=R(int(rec['i']),64),R(int(rec['j']),16)
 footu,footv=map(R,[rec['parentU'],rec['parentV']])
 assert 0<footu<1 and 0<footv<1
 x,n=calc(b,u,v);y,m=calc(a,footu,footv)
 dis=minus(x,y)
 lateral=math.sqrt(sq(cross(dis,m))/sq(m))
 ratio=sq(cross(n,m))*10**20/(sq(n)*sq(m))
 print(k,u,v,float(ratio),math.sqrt(ratio)*1e-10,lateral)
 result.append([k,u,v,rec['parentU'],rec['parentV'],float(ratio),ratio>1,math.sqrt(ratio)*1e-10,lateral,list(map(float,x)),list(map(float,y))])
save('morewitness','case u v parentU parentV ratioSquared exceeds sinAngle footMiss candidate parent',result)
