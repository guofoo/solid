from pathlib import Path
import os,json,re,math
v=Path(os.environ['V']);w=v/'windows'
def cmp(x,y,path=''):
 if x==y:return []
 if type(x)==type(y)==dict:return [z for k in set(x)|set(y) for z in cmp(x.get(k),y.get(k),path+'.'+k)]
 if type(x)==type(y)==list and len(x)==len(y):return [z for i in range(len(x)) for z in cmp(x[i],y[i],path+str(i))]
 return [(path,x,y)]
def data(a,b):
 if a.read_bytes()==b.read_bytes():return 'same'
 dif=cmp(json.loads(a.read_text()),json.loads(b.read_text()))
 vals=[abs(x-y) for pp,x,y in dif if '.at' in pp and type(x)==type(y)==float]
 return f'{len(dif)} changes incl {len(vals)} point coordinates max {max(vals,default=0)}'
names=['ref','ref2','convert','dist2','tie','ownstep']
files=['old-replay-ref/4-saved.solid','new-replay-ref/4-saved.solid','old-replay-ref/replay-ref.solid','new-replay-ref/replay-ref.solid']
for k in names:
 for cmd in ['base','release','type','replace']:
  f=[w/f'{p}-{cmd}-{k}'/('changed-saved.solid' if cmd!='base' else f'base-{k}.solid') for p in ['old','new']]
  print(k,cmd,data(*f))
  files.extend([str(i.relative_to(w)) for i in f])
for prefix in ['old-follow-directed-30.000000001','old-follow-dual','old-follow-ownstep-53','old-follow-collapse3-10.000000001']:
 files.append(prefix+'/'+prefix[4:]+'.solid')
(v/'relinputs').write_text('\n'.join(files)+'\n')
for f in ('oldtrace','tracing'):
 a=(v/(f+'.log')).read_text().split('PROBE old-follow-dual/')[1].split('FAIL')[0]
 if f=='oldtrace':
  import ast
  d=dict(ast.literal_eval(a.rsplit('SOLVED ',1)[1]))
  x,y=d[6],d[7]
 else:
  import ast
  x,y=ast.literal_eval(a.rsplit('after=',1)[1])
 print(f, math.degrees(math.atan2(abs(x[0]-y[0]),abs(x[1]-y[1]))))
