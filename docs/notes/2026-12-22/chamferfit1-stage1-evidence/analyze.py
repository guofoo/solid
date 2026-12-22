import os,csv,sys,math,collections,subprocess
from pathlib import Path
S=Path(os.environ['S'])
def parse(name):
 for line in (S/(name+'.out')).read_text().splitlines():
  if line.startswith('BEGIN '): w=line.split()[1]; b=['-']*5
  if line.startswith('BREP '): b=line.split()[1:]
  if line.startswith('ENDROW'):
   _,key,r,t,v,e,raw,read,u,msg=line.split('\t',9)
   yield key,w,r,t,v,e,raw,read,u,msg,*b
def bisect(tree):
 def status(row):
  key,_,r,t,v,e,raw,read,u,msg,f,ne,nv,um,tol=row
  a,c,h,l,w,s=map(float,key.split())
  return (f==str(7+int(c)),r=='exact',r=='exact' and abs(float(v)-float(t))>float(e))
 groups=collections.defaultdict(dict)
 def add(file):
  for row in parse(tree+'-'+file):
   stem,ss=row[0].rsplit(' ',1)
   groups[stem][float(ss)]=status(row)
 add('grid')
 for j in range(14):
  new=[]
  for stem,rows in groups.items():
   w=float(stem.split()[-1])
   xs=sorted(rows)
   for x,y in zip(xs,xs[1:]):
    if rows[x]==rows[y]:continue
    if y-x<max(0.001*max(abs(x-w),abs(y-w)),1e-15):continue
    new.append(stem+' '+str((x+y)/2))
  if not new: break
  name='bis'+str(j)
  (S/name).write_text('\n'.join(new)+'\n')
  subprocess.run(['bash',S/'run',tree+'-'+name,'target/release/examples/chamferfit',S/name],check=True,env={**os.environ,'FIT_TRACE':'1'})
  add(name)
 out=open(S/(tree+'-bounds.tsv'),'w')
 print('a c h l w\tlo\thi\tleft_weld_exact_miss\tright_weld_exact_miss',file=out)
 for stem,rows in groups.items():
  w=float(stem.split()[-1]);xs=sorted(rows)
  for x,y in zip(xs,xs[1:]):
   if rows[x]!=rows[y]:print(stem,x-w,y-w,*(''.join(str(int(t)) for t in rows[p]) for p in [x,y]),sep='\t',file=out)
if __name__=='__main__':bisect(sys.argv[1])
