import subprocess,json,csv,os
from collections import Counter
paths=subprocess.check_output(['git','ls-files','-z','--','*.solid']).decode().split('\0')[:-1]
counts=Counter()
with open(os.environ['P']+'/m-tracked.tsv','w') as out:
    w=csv.writer(out,delimiter='\t',lineterminator='\n')
    w.writerow(('path','rib_items','shell_items','draft_items'))
    for path in paths:
        items=json.load(open(path))['items']
        rib=[i['id'] for i in items if 'rib' in i]
        shell=[i['id'] for i in items if 'shell' in i]
        draft=[i['id'] for i in items if i.get('extrude',{}).get('draft',0)]
        counts['rib']+=int(bool(rib))
        counts['shell']+=int(bool(shell))
        counts['both']+=int(bool(shell and rib))
        counts['all_three']+=int(bool(shell and rib and draft))
        w.writerow([path,rib,shell,draft])
print(len(paths),dict(counts))
