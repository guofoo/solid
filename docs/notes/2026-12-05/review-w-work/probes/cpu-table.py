from pathlib import Path
import subprocess,resource,sys
o=Path(__file__).resolve().parents[1];f='all-cpu-head.tsv' if len(sys.argv)==1 else 'all-cpu-main.tsv'
existing={}
if len(sys.argv)==1:
 for ln in (o/'build-cpu.tsv').read_text().splitlines():
  q=ln.split();existing[q[0]]=(float(q[1]),float(q[-2]))
with (o/f).open('w') as dest:
 for line in Path('tools/gate/volumes.txt').read_text().splitlines():
  if not line or line.startswith('#'):continue
  p,item,*_=line.split(' | ');i=item.rsplit('#',1)[1];app=o/('cpu' if len(sys.argv)==1 else 'main-display')
  if p in existing:
   print(p,i,*existing[p],sep='\t',file=dest,flush=True);continue
  def cpu():
   r=resource.getrusage(resource.RUSAGE_CHILDREN);return r.ru_utime+r.ru_stime
  start=cpu();r=subprocess.run([app,p+'#'+i],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True);used=cpu()-start
  ms=next((float(ln.split()[-1]) for ln in r.stdout.splitlines() if ln.startswith('MEASURE_CPU ')),0)
  if r.returncode:print(p,r.returncode,r.stdout[-150:],file=sys.stderr)
  print(p,i,round(used,6),ms,sep='\t',file=dest,flush=True)
