from measure import *
import resource,statistics
def cpu():
 r=resource.getrusage(resource.RUSAGE_CHILDREN)
 return r.ru_utime+r.ru_stime
v=collections.defaultdict(list)
with open(P/'paired.tsv','w') as f:
 print('round','variant','builds','triangles','cpu_seconds',sep='\t',file=f)
 for i in range(6):
  for j in (['stock','bench'] if i%2==0 else ['bench','stock']):
   start=cpu()
   triangles=int(subprocess.check_output([P/'target/release'/j]))
   time=cpu()-start
   v[j].append(time)
   print(i,0 if j=='stock' else 5,2000,triangles,time,sep='\t',file=f,flush=True)
print('paired', [(k,statistics.median(a)) for k,a in v.items()])
