from pathlib import Path
import hashlib,re,subprocess,csv
o=Path(__file__).resolve().parents[1]
wt=Path('/Users/edwardtan/git/solid-new/.worktrees/reviewB')
source=Path('/Users/edwardtan/git/solid-new')
def git(*args):return subprocess.check_output(['git','-C',str(wt),*args],text=True).strip()
assert git('rev-parse','HEAD').startswith('84127167')
assert git('status','--short')==''
manifest=(o/'inputs/files').read_text().splitlines()
assert len(manifest)==89
for name in manifest:assert (source/name).read_bytes()==(o/'inputs'/name).read_bytes(),name
for f in ['crates/engine/src/sketch/solver.rs','crates/model/src/document/sketch/trim.rs','crates/model/src/document/sketch/trim/relations.rs','crates/model/src/document/sketch/intersections.rs','crates/model/tests/trim_meetings/trim_table.rs']:
    assert (wt/f).read_bytes()==(o/'faults'/f).read_bytes(),f
print('HEAD',git('rev-parse','HEAD'),'git status --short empty; all 89 input copies match originals; mutant product files restored')
for n,passed in [('compare.log',723),('app-tests.log',880),('engine-sketch.log',197)]:
    t=(o/n).read_text()
    result=re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',t,re.M)
    counts=[sum(map(int,c)) for c in zip(*result)]
    assert counts[0]==passed and counts[1]==0,(n,counts)
    print(n,len(result),'summaries',counts)
for status in ['build-compare','app-tests','demos','volumes','main-geometry','branch-geometry','main-bodies','branch-bodies','main-corpus','branch-corpus','engine-sketch']:
    assert (o/(status+'.status')).read_text().strip()=='0',status
pids=set()
for f in o.glob('*.log'):
    if f.name=='codex.log' or f.stat().st_size>200000:continue
    for n in re.findall(r'^\[makepad-remote\] pid=(\d+) app=solid',f.read_text(errors='replace'),re.M):pids.add(n)
active=subprocess.run(['pgrep','-x','solid'],capture_output=True,text=True).stdout.splitlines()
ours_still=[]
for p in sorted(pids.intersection(active)):
    cmd=subprocess.run(['ps','-p',p,'-o','command='],capture_output=True,text=True).stdout
    if str(o)+'/' in cmd:ours_still.append((p,cmd))
assert not ours_still,ours_still
print('pgrep -x solid checked against',len(pids),'hand-launched app PIDs; no review app running')
with (o/'body-comparison.tsv').open() as f:rows=list(csv.DictReader(f,delimiter='\t'))
assert len(rows)==94 and all(r['main displayed']==r['trim2 displayed'] and r['main first build']==r['trim2 first build'] for r in rows)
print('all 94 final displayed and raw volume results exactly match')

