import os, subprocess as sp,shutil,re
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
repo=Path.cwd();base=Path(os.environ['REVIEW_PLACE']);d=base/'demos';d.mkdir();shutil.copytree(repo/'demos/lib',d/'lib');(base/'tools/gate').mkdir(parents=True);shutil.copyfile(repo/'tools/gate/hang-seconds',base/'tools/gate/hang-seconds')
def test(name,code):
 f=d/(name+'.sh');f.write_text(code)
 r=sp.run(['sh',str(repo/'tools/gate/demos.sh'),str(f)],capture_output=True,text=True)
 print(name,r.returncode,repr(r.stdout),flush=True)
 return r
test('child','( . "$(dirname "$0")/lib/gate.sh"; demo_passed ) &\nwait\nexit 0\n')
for name,mark in [('space',' '),('cr','\\r')]:test(name,'printf "PASS '+name+mark+'\\n"\n')
test('stderr','echo "PASS stderr" >&2\n')
(d/'lib/early.sh').write_text('demo_passed\n')
test('early','. "$(dirname "$0")/lib/gate.sh"\n. "$(dirname "$0")/lib/early.sh"\necho ran > "$1/final-check"\nfalse\ndemo_passed\n')
test('sub','. "$(dirname "$0")/lib/gate.sh"\n( demo_passed )\nfalse\nexit $?\n')
f=d/'same.sh';f.write_text('echo evidence > "$1/frame"; echo bad; exit 1\n')
def same(_):
 r=sp.run(['sh',str(repo/'tools/gate/demos.sh'),str(f)],capture_output=True,text=True);case=Path(re.search('Kept in (.+)',r.stdout)[1]);return case, (case/'output/frame').read_text()
with ThreadPoolExecutor(2) as pool: results=list(pool.map(same,range(2)))
print('concurrent',len(set(row[0] for row in results)),[row[1] for row in results])
