from pathlib import Path
from collections import Counter
import re,os
E=Path(os.environ['E'])
old=(E/'old.out').read_text()
print('putback',Counter(re.findall(r': (edge|face) \d+ named ',old)),old.count(': the file read back does not save byte for byte'),old.count(': said on opening ['),'regression',old.count('("roundtrip'))
print('table',Counter(re.findall(r'^(.+?) on a (?:Linear Pattern|Mirror|Circular Pattern|copy of).*?: ',old,re.M)))
s=(E/'probes.out').read_text()
b=re.findall('namedEdges=(\\d+) faces=(\\d+).*?cross=(\\d+)',s)
print('bodies',len(b),'edges faces cross',list(map(sum,zip(*[list(map(int,a)) for a in b]))),'resolved',s.count(' got=Ok('))
print('END',s.count('END '),'found',s.count('at=Ok('),'cannot verify',s.count('could not verify'),'unheld',s.count('unheld=1'))
print('distinct changed',(E/'spread.out').read_text().count('has changed its ends'))
print('six geometry comparisons',len(re.findall('^REPLAY .*True$',(E/'replay.out').read_text(),re.M)))
print('older forms',len(re.findall('^LEGACY .*True warnings \\[True, True\\]',(E/'legacy.out').read_text(),re.M)))
print('wrong labels',len(re.findall('GRID .*copy 20[12] ',(E/'gridFailure.out').read_text())))
for job in ['app','loftcopies','loftsides','loftnames','refsay','refgone','finish_ties','tracked','engine']:
 f=E/(job+'.out')
 if not f.exists():continue
 rows=re.findall(r'^test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored;',f.read_text(),re.M)
 print(job,*map(sum,zip(*[list(map(int,a)) for a in rows])))
