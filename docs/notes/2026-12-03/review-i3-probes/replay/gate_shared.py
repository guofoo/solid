from pathlib import Path
import os,subprocess,threading,sys
from concurrent.futures import ThreadPoolExecutor
w=Path(os.environ['REVIEW_PLACE']);root=Path.cwd();scripts=w/'demos';(scripts/'lib').mkdir(parents=True);(w/'tools/gate').mkdir(parents=True)
(scripts/'lib/gate.sh').write_bytes((root/'demos/lib/gate.sh').read_bytes());(w/'tools/gate/hang-seconds').write_bytes((root/'tools/gate/hang-seconds').read_bytes())
shared=w/'explicit';shared.mkdir()
producer=scripts/'producer.sh';reader=scripts/'reader.sh'
producer.write_text('. "$(dirname "$0")/lib/gate.sh"\necho frame-from-producer > "$1/frame"\necho WRITTEN\nread continue\ndemo_passed\n')
reader.write_text('. "$(dirname "$0")/lib/gate.sh"\ntest -s "$1/frame" || exit 1\n# This demo generated no frame of its own.\ndemo_passed\n')
# The read waits for the actual second demo to finish. The release deadline bounds the subprocess waits.
budget=int((root/'tools/gate/hang-seconds').read_text())
p=subprocess.Popen(['sh',str(producer),str(shared)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
try:
    import select
    assert select.select([p.stdout],[],[],budget)[0],"producer should write frame"
    assert p.stdout.readline().strip()=='WRITTEN'
    child=subprocess.run(['sh',str(reader),str(shared)],capture_output=True,text=True,timeout=budget)
    print('two scripts given the same explicit folder',child.returncode,child.stdout.strip(),'artifact', (shared/'frame').read_text().strip(),flush=True)
finally:
    stdout,_=p.communicate('continue\n',timeout=budget);print('producer',p.returncode,stdout.strip(),flush=True)
absent=subprocess.run(['sh',str(root/'tools/gate/demos.sh'),str(reader)],capture_output=True,text=True,timeout=budget)
print('release runner gives reader a fresh folder',absent.returncode,absent.stdout.strip(),flush=True)
# A real Solid process exits by its normal quit. This simulates a missing application during a later remote step without provoking a product crash.
ready=scripts/'afterquit.sh';r=root/'target/release/solid-remote';app=root/'target/release/solid'
ready.write_text('. "$(dirname "$0")/lib/gate.sh"\n"$APP" --remote "$1/test.solid" > "$1/app.log" 2>&1 &\np=$!\nlimit=$(demo_deadline)\nwhile ! "$RC" "$p" ui >/dev/null 2>&1; do demo_waiting "$limit" || exit 2; done\n"$RC" "$p" quit >/dev/null || exit 2\nwait "$p" || exit 2\n"$RC" "$p" ui >"$1/after-exit" 2>&1 || echo "remote failed on exited app, pid=$p" >> "$LEDGER"\ntrue\ndemo_passed\n')
env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(w/'data'),SOLID_LOCK_DIR=str(w/'locks'),APP=str(app),RC=str(r),LEDGER=str(w/'ledger'))
z=subprocess.run(['sh',str(root/'tools/gate/demos.sh'),str(ready)],cwd=w,env=env,capture_output=True,text=True,timeout=budget)
print('real exited app then skipped remote assertion',z.returncode,z.stdout.strip(),(w/'ledger').read_text().strip(),flush=True)

