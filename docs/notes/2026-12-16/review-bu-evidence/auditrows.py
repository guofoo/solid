from hand import *
import ast
def scan(file):
 result={}
 for l in list(open(p/(file+'results.out')))+list(open(p/('extra-base' if file=='old' else 'extra-head'))):
  a=l.strip().split('\t')
  if len(a)<4:print('unbuilt',a[0],a[1:3]);continue
  name=Path(a[0]).stem if a[0].startswith('/') else a[0]
  result[name,a[1],a[2]] = a[3:]
 return result
old=scan('old');new=scan('new')
print('rows',len(old),len(new),'missing',old.keys()^new.keys())
c=collections.Counter()
with open(p/'differences','w') as f:
 for key in old.keys()&new.keys():
  name,i,m=key
  if '/' in name or 'shell' in name.lower():
   a,b=old[key],new[key]
   c['tracked' if '/' in name else 'own',m,a[0],b[0]]+=1
   if a[0:2]!=b[0:2]:print(name,i,m,*a[:2],'->',*b[:2],file=f)
print('Shells',sorted(c.items()))
def unit(err):return max(.001,10**math.ceil(math.log10(max(1e-25,2*err))))
def errors(line):
 a=line
 return [*ast.literal_eval(a[9]),float(a[3]),float(a[3])/1000,float(a[5]),*[float(a[7])]*3]
def values(line):
 return [*ast.literal_eval(line[8]),float(line[2]),float(line[2])/1000,float(line[4]),*ast.literal_eval(line[6])]
def windows(*files):
 data={}
 for tag,name,typ,k,op,t in rows(*files):
  name=name.split('@')[0]
  if typ in ['30','150'] or t.get('build_state','')=='building':continue
  data[name]=(tag,t,hand(typ,k,op))
 return data
head=windows('smoke','headwindows','wedge');base=windows('oldwindows')
lost=[];exceed=[];stats=collections.Counter()
centres=[]
with open(p/'compared.tsv','w') as report:
 for name,(tag,t,ref) in head.items():
  key=next((k for k in new if k[0]==name and k[2]==str(':m:' in tag).lower()),None)
  if not key or new[key][0]=='ERR':print('no result',tag);continue
  a,b=old[key],new[key];got=parse(t);ea=errors(a);eb=errors(b);va=values(a);vb=values(b)
  if not got:continue
  if ' kg' in t.get('body_mass',''):
   for seq in [ref,ea,eb,va,vb]:seq[4]/=1000
  was=parse(base[name][1]) if name in base else []
  if b[0]=='A' and len(got)==9 and any(eb[6]>x/2 for x in ref[:3]):
   centres.append([name,eb[6],got[6:],ref[6:]])
  for j,s in enumerate(got):
   if s=='unavailable':continue
   r=ref[j];u=unit(eb[j]) if b[0]=='A' else .001
   diff=abs(float(s)-r)
   label='XYZVMAxyz'[j]
   stats[b[0]]+=1
   print(tag,label,s,r,diff,u,diff/u,eb[j],sep='\t',file=report)
   if diff>u+1e-6:exceed.append((tag,label,s,r,u))
   if j<3 or not was or len(was)<=j or was[j]=='unavailable' or b[0]!='A' or s==was[j] or abs(float(was[j])-r)>unit(ea[j])+1e-6:continue
   loss=round(math.log10(u/unit(ea[j])))
   lost.append((loss,name,label,was[j],s,r,diff,eb[j],abs(vb[j]-r)))
print('stats',stats,'outside',exceed)
print('centres',len(centres),centres)
with open(p/'lost.tsv','w') as f:
 for row in sorted(lost,reverse=True):print(*row,sep='\t',file=f)
