import re,os
from pathlib import Path
r=Path(os.environ['REVIEW'])
def get(name):return dict(re.findall('VOLUME (\\S+) (.*)',(r/(name+'.out')).read_text()))
for i in [2,3]:
 if not (r/('main%d.out'%i)).exists():continue
 a=get('head%d'%i);b=get('main%d'%i)
 print(i,len(a),len(b),a==b,[(k,v,b.get(k)) for k,v in a.items() if b.get(k)!=v][:3])
 print('inexact',sum('Some((false' in v for v in a.values()),'no volume',sum('Some((' not in v for v in a.values()))
names=set(get('head2'))
folders=[p for p in r.iterdir() if p.is_dir() and (p/'app.txt').exists()]
paths=[f for p in folders for f in p.glob('*.solid')]+list(r.glob('head*-*.solid'))+list(r.glob('main*-*.solid'))
old=r.parent.parent/'review-loftnames1/sixth'
paths+=list(r.glob('*.solid'))+[old/a for a in ['../fifth/tagFinish/made.solid','linear/first.solid','mirror/first.solid','double-b/first.solid','close2/part.solid','close3/part.solid','pair/part.solid','near/part.solid']]
unique={p.read_bytes():p for p in paths}
done={(r/name).read_bytes() for name in names}
extra=[os.path.relpath(p,r) for k,p in unique.items() if k not in done]
print(len(folders),sum(1 for p in folders for f in p.glob('*.solid')),len(paths),len(unique),len(extra),extra)
if (r/'main3.out').exists():
 print('unchecked',set(extra)-set(get('head3')))
else:
 (r/'batch2').write_text('\n'.join(extra)+'\n')
