from pathlib import Path
import subprocess as sp,os,sys
dest=Path(__file__).parent
assert os.environ['CARGO_BUILD_JOBS']==os.environ['RUST_TEST_THREADS']=='4'
def get(*args):
 return sp.check_output(args,text=True).strip()
def now():return int(get('/bin/date','+%s'))
test=['cargo','test','--release','--offline','-p','solid']
def task(name,args,env={}):
 assert not get('git','status','--short')
 output=dest/(name+'.txt')
 start=now()
 print(get('/bin/date'),name,get('git','rev-parse','HEAD'),' '.join(args),flush=True)
 with output.open('w') as out:
  code=sp.run(args,stdout=out,stderr=sp.STDOUT,env=dict(os.environ,**env)).returncode
 elapsed=now()-start
 with (dest/'runs').open('a') as counts:print(name,code,elapsed,file=counts)
 print(name,code,elapsed,'seconds',flush=True)
 with output.open(errors='replace') as stream:
  for line in stream:
   if line.startswith(('error','test result:','closing:','finish:','volumes:','demos:','FAIL ')) or line.rstrip().endswith(' FAILED'):print(line.rstrip()[:250],flush=True)
 assert not get('git','status','--short')
 if code:raise SystemExit(code)
for name in sys.argv[1:]:
 if name.startswith('guards'):task(name,test+['--']+['tests::'+x+'::' for x in ['seam','clocks','temp_places','sources','new_features','window','demo_lines']])
 if name.startswith('tables'):task(name,test+['--','bar_answers::','bar_fit::','bar_history::','finish::reach_table::','--nocapture'])
 if name.startswith('build'):task(name,['cargo','build','--release','--offline','-p','solid','-p','solid-remote-client'])
 if name.startswith('full'):task(name,test+['--no-fail-fast'])
 if name.startswith('windows'):task(name,['python3',str(dest/'replay.py')],{'REPORT':str(dest)})
 if name.startswith('demos'):task(name,['tools/gate/demos.sh'],{'MAKEPAD_HIDE_WINDOWS':'1'})
 if name.startswith('volumes'):task(name,['tools/gate/volumes.sh'])
