from data import *
import subprocess
def write(f,m):
 v,ix,t=m
 print(len(v),len(ix),file=f)
 for p in v:print(*p,file=f)
 for j,x in enumerate(ix):print(*x,t[j] if t else 0,file=f)
def save(path,m,tools=None,inner=None):
 with open(path,'w') as f:
  write(f,m)
  if inner:
   print(-1,file=f);write(f,inner)
  else:
   print(len(tools),file=f)
   for j,x in tools:
    print(len(x),file=f)
    for p in x:print(*p,file=f)
def graph(path,args):
 for s in subprocess.check_output(['./graph']+args,stdin=open(path),text=True).splitlines():
  k,*fields=s.split('\t')
  yield k,list(map(json.loads,fields)) if fields!=['empty'] else None
if __name__=='__main__':
 for n,d in cases():
  if n not in selected:continue
  m=d['false'];h=hand(n)
  for kind in ['inner','raw']:
   path=n+'-'+kind+'.in'
   save(path,m['stock'],m['tool'],m['inner'] if kind=='raw' else None)
   for mode,a in graph(path,['original','reverse','center','weld']):
    if a is None:print(n,kind,mode,'empty');continue
    ts=tri(a)
    if mode=='center' and not n.startswith('box'):
     for t in a[0]:t[1]+=float(h['H'])/2
    q=measure(ts,h,'c' if kind=='inner' else 'r')
    print(n,kind,mode,len(ts),a[:2]==m[kind][:2],q['why'],q['vol'],q['area'],q['maxerr'],q['gap'],q['multi'])
