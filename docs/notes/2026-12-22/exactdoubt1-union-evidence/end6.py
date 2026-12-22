from pathlib import Path
from decimal import Decimal
import csv,re,os,subprocess
d,r=map(lambda x:Path(os.environ[x]),('D','R'))
s=(r/'logs/branch-run1.txt').read_text()
cost=list(csv.DictReader(open(d/'cost6.tsv'),delimiter='\t'))
old={k:(float(m),float(n),float(p)) for k,m,n,p in re.findall(r'(NEAR [^\n]*?en=\w+) exact \w+ Vs (\S+) Vw \S+ As (\S+) Aw \S+ Cs (\S+)',s)}
print('ordinary records',len(old),'steps mismatched',sum(old.get(x['row'])!=tuple(float(x['R5'+j]) for j in 'VAC') for x in cost if x['set']=='NEAR'))
t=Decimal('.057')
print('L',32000000*t+(28000*t-4*t*t)*(4000-t))
def clean(y):return y.rstrip('0').rstrip('.') if '.' in y else y
terms={'64000000000','8000000000','184320000','8207857.04','8207857','30710.4','610560'}
for x in cost:
 if len({Decimal(x['unionWritten' if y=='union' else y+'written']) for y in ('union','S4','R5')})>1:
  terms.update(clean(x['unionWritten' if y=='union' else y+'written']) for y in ('union','S4','R5'))
f=d/'terms6.txt'
f.write_text(''.join(t+'\n' for t in sorted(terms)))
cmd=['git','grep','--threads=4','-n','-F','-f',str(f),'--','app/','demos/','crates/','tools/','README.md','CHANGELOG.md']
hit=d/'hits6.txt'
with open(hit,'wb') as h: rc=subprocess.run(cmd,stdout=h).returncode
print('terms',len(terms),'hits',len(hit.read_bytes().splitlines()),'exit',rc)
