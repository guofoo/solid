import os,re,resource
from pathlib import Path
resource.setrlimit(resource.RLIMIT_CPU,(15,15))
s=Path(os.environ['S'])
cmds=dict((a[0],a[1:]) for a in (r.split('\t') for r in (s/'starts.tsv').read_text().splitlines()))
with (s/'runs.tsv').open('w') as out:
 print('name','date','exit','wall_seconds','passed','failed','ignored','time','command',sep='\t',file=out)
 for l in (s/'ends.tsv').read_text().splitlines():
    k,code,elapsed,timing=l.split('\t')
    date,cmd=cmds[k]
    txt=(s/(k+'.out')).read_text()
    rows=re.findall(r'^test result: .*?(\d+) passed; (\d+) failed; (\d+) ignored',txt,re.M)
    counts=[sum(int(r[i]) for r in rows) for i in range(3)]
    if k=='volumes': counts=[int(re.search(r'(\d+) bodies compared',txt).group(1)),0,0]
    print(k,date,code,elapsed,*counts,timing,cmd,sep='\t',file=out)
    print(k,date.split()[3],code,elapsed,counts)
