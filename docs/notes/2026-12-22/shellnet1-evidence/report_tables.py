import re,csv,os,math,collections
from pathlib import Path
d=Path(os.environ['D'])
def table(name,cols,rows):
 with open(d/(name+'.tsv'),'w') as f:
  writer=csv.writer(f,delimiter='\t',lineterminator='\n')
  writer.writerow(cols.split());writer.writerows(rows)
def lines(name):
 for s in (d/(name+'.log')).read_text().splitlines():yield s.split(' ... ')[-1]
def routes(name):
 rows={}
 for l in lines(name):
  a=l.split('\t')
  if a[0]=='ERR':rows[a[1]]=['refused','-','-',a[2]]
  if a[0]=='BUILT':rows[a[1]]=['exact' if a[2]=='true' else ('AtSize' if 'at its size' in a[-2] else 'triangles'),a[3],a[4],a[-2]]
 return rows
def posts(name):
 rows={}
 for l in lines(name):
  if not l.startswith('ROW\t'):continue
  _,x,y,c,e,v,a,vs,ve,ars,are,w,reason=l.split('\t')
  rows[(x,y,c)]=['exact' if e=='true' else ('AtSize' if 'at its size' in reason else 'triangles'),v,a,reason,vs,ve,ars,are,w]
 return rows
def hand(c):
 r,h,t=12,20,2
 i=c-t*(2-math.sqrt(2))
 def vol(r,h,c):return math.pi*(r*r*h-(r-c/3)*c*c)
 def skin(r,h,c):return math.pi*((r-c)**2+(2*r-c)*c*math.sqrt(2)+2*r*(h-c))
 return vol(r,h,c)-vol(r-t,h-t,i),skin(r,h,c)+skin(r-t,h-t,i)+math.pi*(r*r-(r-t)**2)
if (d/'after.log').exists():
 b,a=map(routes,['before','after'])
 assert b.keys()==a.keys()
 for t,pred in [('tracked',True),('far',False)]:
  keys=[k for k in b if k.startswith('part_')==pred]
  print(t,len(keys),collections.Counter(a[k][0] for k in keys),[k for k in keys if a[k]!=b[k]])
  table(t,'case before V0 A0 why0 after V1 A1 why1 same',[[k,*b[k],*a[k],a[k]==b[k]]for k in keys])
b,a=map(posts,['postsBefore','refinedPosts'])
print('posts',len(a),collections.Counter(r[0] for r in a.values()),[k for k in a if b[k]!=a[k]])
table('posts','x y c handV handA before V0 A0 why0 after V1 A1 why1 shownV errorV shownA errorA maxVertexResidual same',[[*k,*hand(float(k[2])),*b[k][:4],*a[k],b[k]==a[k]] for k in a])
runs=[]
for s in (d/'times.tsv').read_text().splitlines():
 n,start,status,sec,cmd=s.split('\t')
 data=(d/(n+'.log')).read_text()
 r=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',data)
 cpu=sum(float(x)for x in re.findall(r'^(?:user|sys) ([0-9.]+)$',data,re.M))
 runs.append([n,start,status,sec,*[sum(int(v[i]) for v in r) for i in range(3)],round(cpu,2),cmd])
table('runs','run start exit seconds passed failed ignored cpu command',runs)
print('cpu',sum(row[7] for row in runs))
