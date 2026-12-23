import subprocess as sp,sys,os,resource,pathlib,time
p=pathlib.Path(__file__).parent
name=sys.argv[1]
cmd=sys.argv[2:]
start=sp.check_output(['date'],text=True).strip()
t=time.time()
print(start,name,flush=True)
used=sum(float(x.split('\t')[4]) for x in (p/'runs.tsv').read_text().splitlines() if 'flare_probe' in x)
def limited():
 if 'flare_probe' in cmd:
  cap=max(1,int(3590-used))
  resource.setrlimit(resource.RLIMIT_CPU,(cap,cap))
if 'flare_probe' in cmd and used>=3588:sys.exit(3)
with open(p/(name+'.out'),'w') as f:
 r=sp.run(cmd,preexec_fn=limited,stdout=f,stderr=sp.STDOUT,env=dict(os.environ,FLARE=str(p),TRIAL=name))
u=resource.getrusage(resource.RUSAGE_CHILDREN)
s=f'{start}\t{name}\t{r.returncode}\t{time.time()-t:.2f}\t{u.ru_utime+u.ru_stime:.2f}\t{" ".join(cmd)}'
print(s)
with open(p/'runs.tsv','a') as f:print(s,file=f)
print((p/(name+'.out')).read_text()[-900:])
sys.exit(r.returncode)
