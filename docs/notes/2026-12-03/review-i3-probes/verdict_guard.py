from pathlib import Path
import os,shutil,subprocess
p=Path(os.environ['REVIEW_PLACE']);r=Path.cwd();shutil.copytree(r/'demos',p/'demos');(p/'tools/gate').mkdir(parents=True);shutil.copy2(r/'tools/gate/hang-seconds',p/'tools/gate/hang-seconds');(p/'app').mkdir()
check=p/'demo-lines';subprocess.run(['rustc','--edition=2021','--test','app/src/tests/demo_lines.rs','-o',str(check)],env=dict(os.environ,CARGO_MANIFEST_DIR=str(p/'app')),check=True)
(p/'demos/lib/check-initial.sh').write_text('demo_passed\n')
for name,body in [('early','. "$(dirname "$0")/lib/check-initial.sh"\n'),('background','( demo_passed ) &\nwait\nexit 0\n')]:
 f=p/'demos'/(name+'.sh')
 f.write_text('set -e\n. "$(dirname "$0")/lib/gate.sh"\n'+body+'echo reached >> "$I3_MARK"\nfalse\ndemo_passed\n')
 marker=p/(name+'.mark'); env=dict(os.environ,I3_MARK=str(marker))
 result=subprocess.run([str(check)],env=env,text=True,capture_output=True);gate=subprocess.run(['sh',str(r/'tools/gate/demos.sh'),str(f)],env=env,text=True,capture_output=True)
 print(name,'source guard',result.returncode,'release check',gate.returncode,gate.stdout.strip(),'final verification reached',marker.exists(),flush=True)
 if result.returncode:print(result.stdout[-900:])
