from pathlib import Path
from collections import Counter
import re,os
s=Path(os.environ['S'])
stats=Counter()
counts={}
rows=[]
changes={}
def canon(snapshot):
    x,rev=snapshot.rsplit(' ',1)
    return re.sub(r'revision: (\d+)',lambda m:'revision: '+('current' if m[1]==rev else 'other'),x)
for line in (s/'matrix-first.out').read_text().splitlines():
    if line.startswith('BH HAND'):
        _,_,h,n,info=line.split(' ',4)
        counts[h]=int(n)
    elif line.startswith('BH PANIC'):print(line)
    elif line.startswith('BH RESULT'):
        _,_,h,k,kept,retry,file=line.split()
        rows.append((h,k,kept,file))
    elif line.startswith('BH CHANGE'):
        _,_,h,k,data=line.split(' ',4)
        before,after=data.split(' => ')
        after,comp=after.split(' | ')
        actual,expected=comp.split(' vs ')
        if canon(actual)!=canon(expected):changes[h,k]=canon(actual)+' vs '+canon(expected)
    elif line.startswith('BH SKIP'):
        _,_,h,k,data=line.split(' ',4)
        rows.append((h,k,'skip','-'))
        print('no refusal',h,k,data[:90])
print('hand scheduled completed refused changed-on-refusal different-retry-state different-file')
for h,number in counts.items():
    local=[r for r in rows if r[0]==h]
    metrics=(number,len(local),sum(r[2]!='skip' for r in local),sum(r[2]=='kept=false' for r in local),sum((r[0],r[1]) in changes for r in local),sum(r[3]=='file=false' for r in local))
    stats.update(dict(enumerate(metrics)))
    print(h,*metrics)
print('TOTAL',len(counts),*(stats[i] for i in range(6)))
for h,k,kept,file in rows:
    if 'false' in kept+file or (h,k) in changes:print('different',h,k,kept,file,changes.get((h,k),''))
(s/'matrix.tsv').write_text('hand\tinput\tkept\tstate_after_retry_matches\tsame_document\n'+''.join(f'{h}\t{k}\t{kept}\t{(h,k) not in changes if kept!="skip" else "-"}\t{file}\n' for h,k,kept,file in rows))
