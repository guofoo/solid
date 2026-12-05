from pathlib import Path
from hashlib import sha256
import csv, re
r=Path(__file__).resolve().parents[1]
records=[]
for i,filename in enumerate((r/'parts/files').read_text().splitlines()):
 a,b=[r/(label+'-solutions')/f'{i:03}.txt' for label in ('main','branch')]
 name=filename[:-6];fileFor=lambda build: r/((build+'-cc-corrected' if name=='circle-circle-coincident' else build+'-'+name)+'-noedit.solid')
 state=[p.read_text().splitlines() for p in (a,b)]
 rows=lambda j,head:' | '.join(l[len(head):] for l in state[j] if l.startswith(head))
 orig=(r/'parts'/filename).read_bytes()
 digest=lambda f:sha256(f.read_bytes()).hexdigest()
 records.append((filename,len([l for l in state[0] if l.startswith('P ')]),rows(0,'STATE '),rows(1,'STATE '),rows(0,'V '),rows(1,'V '),digest(fileFor('main')),digest(fileFor('branch')),a.read_bytes()==b.read_bytes(),fileFor('main').read_bytes()==orig))
with (r/'logs/personal-corpus.csv').open('w') as out:
 w=csv.writer(out);w.writerow(('file','solved points','main sketch / freedom / redundant','branch sketch / freedom / redundant','main body / volume / exact / reason','branch body / volume / exact / reason','main window Save SHA256','branch window Save SHA256','all model figures identical as printed','main save equals input'));w.writerows(records)
fixture=r/'src/crates/model/tests/fixtures/opens-as-main/corpus.txt'
rows=fixture.read_text().splitlines();normalized=[rows[i-1][5:] for i,row in enumerate(rows) if row=='same_bytes false']
(r/'logs/normalized-inputs.txt').write_text('\n'.join(normalized)+'\n')
print(len(records),'records;',sum(q[8] for q in records),'identical full precision model reports;',len(normalized),'stock inputs normalize')

