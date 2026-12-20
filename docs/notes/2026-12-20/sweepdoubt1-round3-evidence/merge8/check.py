from pathlib import Path as P
import csv,subprocess as sp,os,collections as c,math
def git(*args):return sp.check_output(['git',*args],text=True)
f=P(os.environ['F'])
d=f.parent
with open(d/'round3_stat.txt','w')as file:
 for pair in [('35ad3cdb','HEAD'),('35ad3cdb','9c9bd668'),('9c9bd668','HEAD'),(git('merge-base','35ad3cdb','HEAD^2').strip(),'9c9bd668')]:
  stat=git('diff','--stat',*pair,'--','crates','CHANGELOG.md')
  print(*pair,stat.splitlines()[-1])
  print(*pair,stat,sep='\n',file=file)
for a in ['9c9bd668','35ad3cdb']:
 old=git('show',a+':CHANGELOG.md').splitlines()
 new=P('CHANGELOG.md').read_text().splitlines()
 i=iter(new)
 print(a,len(old),len(new),all(x in i for x in old))
for t in P('crates/model/tests').iterdir():
 s=''.join(p.read_text()for p in ([t] if t.is_file()and t.suffix=='.rs' else t.rglob('*.rs')))
 if t.is_dir() and t.with_suffix('.rs').exists():s+=t.with_suffix('.rs').read_text()
 if any(a in s.lower()for a in ['sweep','chamfer','fillet']) and any(a in s.lower()for a in ['.volume','.area','.centre','shown_','measure','volume(']):print(t.stem,end=' ')
print()
read=lambda p:csv.DictReader(open(d/p),delimiter='\t')
for x in read('round3_misses.tsv'):
 if x['route']!='new':continue
 print(x['group'],x['shape'],x['deg'],x['r'],x['size'],round(float(x['f'])/min(float(x['r'])*float(x['size']),(1-.625*float(x['size']))*float(x['r'])*math.radians(float(x['deg']))),2),x['same'],x['fv'][:9],x['fa'][:9],x['vstep_out'],x['astep_out'],x['missing'])
