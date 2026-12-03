from pathlib import Path
import os,subprocess
from concurrent.futures import ThreadPoolExecutor
root=Path.cwd()
work=Path(os.environ['REVIEW_PLACE'])
ds=work/'demos';ds.mkdir()
(work/'tools/gate').mkdir(parents=True)
(work/'tools/gate/hang-seconds').write_bytes((root/'tools/gate/hang-seconds').read_bytes())
(ds/'lib').mkdir();(ds/'lib/gate.sh').write_bytes((root/'demos/lib/gate.sh').read_bytes())
(ds/'helper').write_text('echo "PASS $(basename "$1" .sh)"\n')
def trial(n,script):
    p=ds/(n+'.sh')
    p.write_text('. "$(dirname "$0")/lib/gate.sh"\n'+script+'\n')
    for label,cmd in [('gate',['sh',str(root/'tools/gate/demos.sh'),str(p)]),('default',['sh',str(p)])]:
        r=subprocess.run(cmd,capture_output=True,text=True)
        print(n,label,'rc',r.returncode,r.stdout.strip(),r.stderr.strip(),flush=True)
trial('older','echo PASS; false')
trial('after','printf "PASS %s\\n" after; false')
trial('crash','python3 -c "import sys; sys.exit(86)" || echo "app exited 86" >&2\necho "continuing"\ndemo_passed')
trial('helper','sh "$(dirname "$0")/helper" "$0"; exit 7')
trial('valid','true; demo_passed')
p=ds/'together.sh'
p.write_text('. "$(dirname "$0")/lib/gate.sh"\necho "$1" >> "$TRACE"; true; demo_passed\n')
trace=work/'seen';env=dict(os.environ,TRACE=str(trace))
def launch(_):return subprocess.run(['sh',str(root/'tools/gate/demos.sh'),str(p)],cwd=work,env=env,capture_output=True,text=True)
with ThreadPoolExecutor(2) as pool:
    print('two simultaneous',[(r.returncode,r.stdout.strip()) for r in pool.map(launch,range(2))], 'distinct directories',len(set(trace.read_text().splitlines())))

