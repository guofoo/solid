from pathlib import Path
import os,resource,collections
resource.setrlimit(resource.RLIMIT_CPU,(15,15))
s=Path(os.environ['S'])
def table(lines):
 d={x.split('\t')[0]:x.split('\t')[1:] for x in lines}
 assert len(d)==432,len(d)
 return d
main=table(Path('crates/model/tests/shell_corners/main.tsv').read_text().splitlines()[1:])
def record(name):
 return table(x for p in sorted((s/name).glob('*.tsv')) for x in p.read_text().splitlines())
off=record('off')
on=record('on')
with (s/'corners.tsv').open('w') as out,(s/'vs_main.tsv').open('w') as old:
 for f in (out,old):
  print('key','main_route','main_V','main_class','off_route','off_V','off_class','on_route','on_V','on_class','sharp','rolled','main_words','off_words','on_words',sep='\t',file=f)
 for k,a in main.items():
  b,c=off[k],on[k]
  assert a[3:5]==b[3:5]==c[3:5]
  for f in [out]+([old] if a!=c else []):
   print(k,*a[:3],*b[:3],*c[:3],*a[3:5],a[5],b[5],c[5],sep='\t',file=f)
print('different K off->on',[(k,b,on[k]) for k,b in off.items() if b!=on[k]][:10],sum(b!=on[k] for k,b in off.items()))
print('main->on',collections.Counter((a[2],on[k][2]) for k,a in main.items() if a!=on[k]))
print('joined',collections.Counter(x[2] for x in on.values()))
