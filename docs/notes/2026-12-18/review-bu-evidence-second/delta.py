from pathlib import Path
from hand import parse
import os,collections,json
p=Path(os.environ['SECOND'])
prev={}
for line in open(p.parent/'compared.tsv'):
 tag,key,s,truth,miss,step,ratio,error=line.strip().split('\t')
 prev.setdefault(tag.split('@')[0],{})[key]=s,float(truth),float(step),float(error)
def records(file):
 for line in open(p/(file+'.out')):
  if line.startswith(('h:','b:')):
   name,t=line.strip().split(' ',1);yield name.split('@')[0],json.loads(t)
now=dict(records('matrix'));by=collections.Counter()
out=open(p/'delta.tsv','w');alerts=[]
for tag,t in now.items():
 values=parse(t);mode='A' if 'about' in t.get('measure','') else 'E'
 by[mode,'parts']+=1
 for i,key in enumerate('XYZVMAxyz'):
  s=values[i] if i<len(values) else 'unavailable'
  if key not in prev[tag]:
   if s!='unavailable':alerts.append((tag,key,s,'new'))
   continue
  old,ref,step,err=prev[tag][key]
  if s=='unavailable':
   by[mode,'gone',key]+=1
   if key.islower() and step<prev[tag][key.upper()][1]:alerts.append((tag,key,old,s,'step too small',step,prev[tag][key.upper()][1]))
   elif key.isupper() and float(old)!=0.:alerts.append((tag,key,old,s,'missing'))
   print(tag,mode,key,old,s,ref,step,'hidden',sep='\t',file=out)
   continue
  by[mode,'written']+=1
  if s!=old:alerts.append((tag,key,s,old,'changed'))
  ratio=abs(float(s)-ref)/step
  if ratio>1:alerts.append((tag,key,ratio))
  print(tag,mode,key,old,s,ref,step,ratio,sep='\t',file=out)
print('reads,baseline,missing',len(now),len(prev),len(set(prev)-set(now)))
print(by);print(len(alerts),alerts[:10]);out.close()
for mode in 'EA':
 z=[a for a in (line.strip().split('\t') for line in open(p/'delta.tsv')) if a[1]==mode and a[-1]!='hidden'];print(max(z,key=lambda a:float(a[-1])))
if (p/'sample.out').exists():
 b=dict(records('sample'));n=0
 for tag,t in b.items():
  if tag.startswith('b:') and 'h'+tag[1:] in now:
   v=now['h'+tag[1:]]
   if parse(v)!=parse(t) or v.get('build_state','') or t.get('build_state',''):print('sample difference',tag,v,t)
   else:n+=len(parse(t))
 print('sample',len(b),n)
