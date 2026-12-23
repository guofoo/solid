from pathlib import Path
from analyze import write
import sys,csv,math,subprocess,collections,resource,re
resource.setrlimit(resource.RLIMIT_CPU,(110,110))
p=Path(__file__).parent
def pairs(name):
 data=[]
 for row in (p/(name+'.out')).read_text().splitlines():
  if row.startswith('DATA\t'):
   r=dict(zip('saved scale drilled mode pickedV pickedA handV handA rawV rawA v dv stepV printedV a da stepA printedA bottom exact why'.split(),row.split('\t')[1:]))
   r['case']=('saved' if r['saved']=='true' else 'k'+r['scale'])+('Trio' if r['drilled']=='true' else 'Pair')
   for q in ('V','A'):
    d=abs(float(r['hand'+q])-float(r[q.lower()]))
    r['inside'+q]=d<=float(r['d'+q.lower()])
    r['inStep'+q]=abs(float(r['hand'+q])-float(r['printed'+q]))<=float(r['step'+q])
   data.append(r)
 assert len(data)==18
 write(name,data)
 return {(r['case'],r['mode']):r for r in data}
a,b=pairs('pairMain'),pairs('pairHead')
deltas=[]
for k,mode in b:
 if mode!='mesh':continue
 x,y=b[k,mode],b[k,'kernelStock']
 z={'case':k}
 for q in ('V','A'):
  d=float(x['raw'+q])-float(y['raw'+q])
  z['meshMinusLink2'+q]=d
  z['bothCover'+q]=abs(d)<=min(float(r['d'+q.lower()]) for r in (x,y))
  z['bothHoldHand'+q]=x['inside'+q] and y['inside'+q]
  z['hand'+q]=x['hand'+q]
 for label,r in [('oldMesh',a[k,mode]),('newMesh',x),('oldWindow',a[k,'ordinary']),('newWindow',b[k,'ordinary']),('link2',y)]:
  for fld in 'rawV rawA v dv a da printedV printedA bottom'.split():z[label+'_'+fld]=r[fld]
 deltas.append(z)
 print(*list(z.values())[:9],*[z[l+'_printedV'] for l in ['oldMesh','newMesh','oldWindow','newWindow']])
write('changes',deltas)
patterns=collections.defaultdict(set)
for rev in ('bd5a8c13','HEAD'):
 raw=subprocess.check_output(['git','show',rev+':crates/model/tests/chamferend/cells.txt'],text=True)
 for line in raw.splitlines()[1:]:
  wall,op,built,hand,err,*_=line.split(' | ')
  for n in (built,hand,err):
   patterns[n].add('cells '+rev)
for src,data in [('base',a),('head',b)]:
 for (key,mode),row in data.items():
  for fld in 'rawV rawA pickedV pickedA handV handA v a'.split():
   num=row[fld]; val=float(num)
   for n in [num,f'{val:.6f}',f'{val:.3f}',f'{val:.1f}']:
    patterns[n].add(src+' '+key+' '+mode+' '+fld)
for label in ('torusBefore','torusAfter'):
 for line in (p.parent/'s2'/(label+'.out')).read_text().splitlines():
  if line.startswith('DATA\t'):
   raw=line.split('\t')[6]
   patterns[raw].add(label)
(p/'numbers').write_text('\n'.join(sorted(patterns))+'\n')
out=[]
for rev in ['bd5a8c13','HEAD']:
 cmd=['git','grep','--threads=4','-n','-F','-f',str(p/'numbers'),rev,'--','app/','demos/','crates/','tools/']
 res=subprocess.run(cmd,text=True,capture_output=True)
 assert res.returncode==0,res.stderr
 (p/(rev+'.grep')).write_text(res.stdout)
 rx=re.compile('|'.join(re.escape(t) for t in sorted(patterns,key=len,reverse=True)))
 for line in res.stdout.splitlines():
  _,path,no,body=line.split(':',3)
  why='baseline record' if rev!='HEAD' else 'record checked by chamferend'
  if not path.endswith('chamferend/cells.txt'):why='inspect'
  out.append({'revision':rev,'path':path,'line':no,'hits':','.join(sorted(set(rx.findall(body)))),'action':why,'text':body.strip()})
 print(rev,len(res.stdout.splitlines()))
write('hits',out)
write('patterns',[{'number':n,'source':' | '.join(sorted(r))} for n,r in sorted(patterns.items())])
print(len(patterns),'patterns',collections.Counter(r['path'] for r in out))
