from pathlib import Path
import sys,os,subprocess,shutil
o=Path(os.environ['O']);repo=Path.cwd();w=Path(os.environ['REVIEW_PLACE']);d=w/'demos'; d.mkdir()
(w/'tools/gate').mkdir(parents=True);shutil.copyfile('tools/gate/hang-seconds',w/'tools/gate/hang-seconds');(d/'lib').mkdir();shutil.copyfile('demos/lib/gate.sh',d/'lib/gate.sh')
(d/'fixtures').symlink_to(repo/'demos/fixtures');(w/'target').symlink_to(repo/'target')
shutil.copyfile('demos/lib/verdict.sh',d/'lib/verdict.sh')
s=Path('demos/v0.16.sh').read_text().replace(chr(10)+'PY'+chr(10)+'demo_passed',chr(10)+"print('PASS v0.16',flush=True)"+chr(10)+'PY'+chr(10)+'demo_passed')
s=s.replace('unset SOLID_DATA_DIR','export SOLID_DATA_DIR="$TMPDIR/custom-data"').replace("print('PASS v0.16',flush=True)","print('PASS v0.16',flush=True)\nraise RuntimeError('injected final verification failure')")
s=s.replace("assert w.proc.poll() is not None","assert w.proc.poll()==0\n            with open(os.environ['PROCESS_LEDGER'],'a') as own: print(w.proc.pid,w.proc.returncode,file=own)")
s=s.replace("\ndemo_passed\n","\necho reached-demo-pass >> \"$PROCESS_LEDGER\"\ndemo_passed\n")
(d/'v0.16.sh').write_text(s)
def run(*args):
    env=dict(os.environ,PROCESS_LEDGER=str(o/'i3logs/gate-processes'))
    return subprocess.run(['sh',str(repo/'tools/gate/demos.sh'),*map(str,args)],cwd=w,env=env,capture_output=True,text=True)
r=run(d/'v0.16.sh');print('actual script final-check injection',r.returncode,r.stdout,r.stderr,flush=True)
a=w/'first';b=w/'second';a.mkdir();b.mkdir()
(a/'same.sh').write_text('echo "failed-output" > "$1/evidence"; echo FAILED; exit 1\n')
(b/'same.sh').write_text('echo "PASS same"\n')
r=run(a/'same.sh',b/'same.sh');print('duplicate names',r.returncode,r.stdout,r.stderr,flush=True)
retained=Path(r.stdout.split('Kept in ')[1].splitlines()[0])
print('retained path exists',retained.exists(),'failed evidence exists',(retained/'output/evidence').exists(),flush=True)

