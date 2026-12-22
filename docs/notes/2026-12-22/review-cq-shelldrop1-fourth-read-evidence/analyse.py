from summary import *
from decimal import Decimal as Dec,getcontext
getcontext().prec=70
def gap(n):
 result=[]
 for x,j,a,bd,v in rows(n,'GAP'):
  r=[Dec.from_float(t) for t in ast.literal_eval(a)]
  o,u,w,p,m=[r[i:i+3] for i in range(0,15,3)]
  cross=[u[i-2]*w[i-1]-u[i-1]*w[i-2] for i in range(3)]
  def off(o):
   return abs(sum((p[i]-o[i])*cross[i] for i in range(3)))/sum(c*c for c in cross).sqrt()-2
  g=off(o);h=off(m)
  result.append([float(x),j,float(g),float(h),bd,v,float(g-Dec('1e-6')),float(g-h)])
 save(n,'place j trueError midpointError direct verify excess difference',result)
 print(n,collections.Counter(r[5] for r in result))
 ok=[r for r in result if r[5]=='Ok(None)' and r[6]>0]
 if ok: print('outside',len(ok),'first',min(ok),'worst',max(ok,key=lambda r:r[6]),'max100m',max((r for r in ok if r[0]==1e8),key=lambda r:r[6],default=None))
def syn():
 for n in ['syn_after2','syn_before','syn_words']:
  if not (D/(n+'.log')).exists(): continue
  save(n+'_rev','case parent degree radius delta shift tilt carrier reference direct angle distance missed ok volume aux',rows(n,'REV'))
  save(n+'_guess','tilt shift dr reference candidate d a',rows(n,'GUESS'))
  save(n+'_far','style axis place nominal measured inside carrier message',rows(n,'FAR'))
  print(n,len(rows(n,'VERDICT')),collections.Counter([r[-1]=='None' for r in rows(n,'FAR') if float(r[3])>1.]))
  print(collections.Counter([r[0] for r in rows(n,'REV') if r[-3]=='true']))
  print('guess',collections.Counter([r[2] for r in rows(n,'GUESS') if r[4]=='true']))
 def outputs(n):
  state='';start='';r=[]
  for line in (D/(n+'.log')).read_text().splitlines():
   if line.startswith('test ops::'):state=line.split('::cq5::')[-1].split(' ... ')[0];line=line.split(' ... ')[-1]
   if line.startswith(('BEGIN','CASE','START')):start=line
   if state in ['gap','farcontrols','reach']:continue
   if line.startswith('VERDICT\t'):r.append([state,start,line.split('\t')[1]])
  return r
 a,b,c=map(outputs,['syn_before','syn_after2','syn_words'])
 print('matched?',len(a),len(b),len(c),a[:1],b[:1])
 if len(a)==len(b)==len(c):
  report=[]
  for x,y,z in zip(a,b,c):
   if x[:2]!=y[:2] or y[:2]!=z[:2]:print('mismatch',x[:2],y[:2],z[:2]);break
   report.append([*x,y[-1],z[-1],(y[-1]=='Ok(None)')!=(z[-1]=='Ok(None)'),y[-1]!=z[-1]])
  save('verdicts','probe case before after undone moves reword',report)
  print('word changes',collections.Counter(r[0] for r in report if r[-1]),sum(r[-2] for r in report))
def real(n):
 vs={'box4':(152832,78208),'box8':(284672,74752),'fil':(309278.5828074013,80336.70763168007),'turn':(3116.4599123610747,3242.1236185046664),'post':(3314.9829176981348,3462.3092576449285)}
 vs['limit']=vs['box8']
 out=[]
 for row in rows(n,'ROW'):
  key,e,v,a,c,d,h,sv,sa,wv,wa,why=row
  tag,x,y=key.split('_');tag=tag.rstrip('M')
  hv,ha=vs[tag] if tag!='ring' else [m*math.pi*(float(x)+5) for m in (216,224)]
  dv,da=float(v)-hv,float(a)-ha
  out.append([*row,hv,ha,dv,da,abs(dv)>float(d),abs(da)>float(h)])
 save(n,'key exact V A C errV errA stepV stepA showV showA why handV handA dv da outV outA',out)
 print('above',[(r[0],r[1],r[-2],r[-1]) for r in out if r[-1] or r[-2]])
 print('by class',collections.Counter((r[0].split('_')[0],r[1]) for r in out))
 print('max exact',[(n,max(abs(r[-4]) for r in out if r[1]=='true' and r[0].startswith(n)),max(abs(r[-3]) for r in out if r[1]=='true' and r[0].startswith(n))) for n in ['post','turn','fil','box']])
if __name__=='__main__':
 syn()
 for n in ['routes_after','routes_before']:real(n)
