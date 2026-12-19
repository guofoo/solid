from pathlib import Path
from collections import Counter
def lines(r):
 s=Path('probe-'+r+'-corpus.txt').read_text().splitlines()
 out=sorted(x for x in s if x.startswith(('ROW ','FILE ','NOHISTORY ')))
 rows=[x for x in out if x.startswith('ROW ')]
 print(r,len(rows),sum(x.startswith('FILE ') for x in out),sum(x.startswith('NOHISTORY ') for x in out),sum(' Some("' in x for x in rows),sum('Some((true,' in x for x in rows),sum('Some((false,' in x for x in rows))
 Path('review2-corpus-'+r+'.txt').write_text('\n'.join(out)+'\n')
 return Counter(out)
a,b=map(lines,['bad73086','8ad485e5'])
print('difference',len(a-b),len(b-a))
print(list(a-b)[:5],list(b-a)[:5])
