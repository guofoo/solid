from pathlib import Path
import os,sys,re
r=Path(os.environ['R'])
for name in sys.argv[1:]:
    p=r/(name+'.txt')
    if not p.exists():continue
    times=re.findall(' '+name+r' rc=(\d+) seconds=(\d+)',(r/'times').read_text())
    runs=re.split(r'(?m)^\s*(?:Running |Doc-tests )',p.read_text())
    sums=[0]*5
    for run in runs:
        result=re.search(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered',run)
        if not result:continue
        values=list(map(int,result.groups()))
        sums=[a+b for a,b in zip(sums,values)]
        if any(k in run.splitlines()[0] for k in ['refsay','refgone','part_references','replace_reference_parts','delete_references','release_reference']) or any(values[1:3]):
            print(run.splitlines()[0].split(' (')[0],result[0])
    print(name,times,'passed failed ignored measured filtered',sums)
