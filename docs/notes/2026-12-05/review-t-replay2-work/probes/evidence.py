from pathlib import Path
import json,math,hashlib,re
r=Path(__file__).resolve().parents[1]
def read(name):return json.loads((r/(name+'.solid')).read_bytes())['items'][0]['sketch']
def gaps(name):
 s=read(name);points={x['id']:x['at'] for x in s['points']};cs={x['id']:x for x in s['curves']}
 for c in s['constraints']:
  if c['type'] not in ['tangent','tangent_at']:continue
  a,b=cs[c['a']],cs[c['b']]
  if a['type']=='line' or b['type']=='line':
   if b['type']=='line':a,b=b,a
   p,q=points[a['a']],points[a['b']];o=points[b['center']];x,y=q[0]-p[0],q[1]-p[1];t=((o[0]-p[0])*x+(o[1]-p[1])*y)/(x*x+y*y);rr=b.get('radius',None)
   if rr is None:rr=math.dist(o,points[b['start']])
   gap=abs(math.dist(o,[p[0]+x*t,p[1]+y*t])-rr)
   print(name,'id',c['id'],c['type'],'support gap mm',gap,'foot parameter',t)
  else:
   d=math.dist(points[a['center']],points[b['center']]);ra=a['radius'];rb=b['radius'];print(name,c['id'],'round gap',min(abs(d-ra-rb),abs(d-abs(ra-rb))))
for n in ['line-release-saved','round-both-saved','round-frozen-42-saved','joint-window-saved','f-copy-False' if (r/'f-copy-False.solid').exists() else 'f-copy-false','f-mirror-offset','lever-trimmed']:gaps(n)
for name in ['reverse-angle-window-saved','angle-false-after','point-centre-saved','weld-window-saved']:
 s=read(name);pts={x['id']:x['at'] for x in s['points']};print(name,[(c['id'],pts[c['a']],pts[c['b']],math.dist(pts[c['a']],pts[c['b']])) for c in s['curves'] if c['type']=='line'])
for f in sorted(r.glob('exit*-pre.solid')):
 base=f.name[:-10];a=f.read_bytes();print(base,*[(suffix,(r/(base+suffix)).read_bytes()==a) for suffix in ['-immediate.solid','-next.solid'] if (r/(base+suffix)).exists()])
for a,b in [('hand-unheld-input.solid','hand-ns.solid'),('../replay/round-gap-saved.solid','damaged.solid'),('hand-unheld-input.solid','hand-save-saved.solid')]:
 x=(r/a).read_bytes();y=(r/b).read_bytes();print(a,b,'identical' if x==y else 'different',len(x),len(y),hashlib.sha256(y).hexdigest())
def fnv(data):
 h=0xcbf29ce484222325
 for byte in data:h=((h^byte)*0x100000001b3)&0xffffffffffffffff
 return f'{h:016x}'
corpus=(r/'src/crates/model/tests/fixtures/opens-as-main/corpus.txt').read_text()
blocks=re.split(r'^file ',corpus,flags=re.M)[1:];counts=[0,0,0];bad=[]
for i,blk in enumerate(blocks):
 name=blk.splitlines()[0];a=(r/'main-raw'/f'{i:03}.solid').read_bytes();b=(r/'branch-raw'/f'{i:03}.solid').read_bytes()
 counts[0]+=a==b
 if 'same_bytes true' in blk:counts[1]+=(r/'src'/name).read_bytes()==a
 else:
  m=re.search(r'saved_bytes fnv([a-f0-9]{16}) length(\d+)',blk);ok=m and m.group(1)==fnv(a) and int(m.group(2))==len(a);counts[2]+=bool(ok)
  if not ok:bad.append(name)
print('537 raw files: same saves, unchanged matching inputs, matching changed-input records',counts,'bad',bad)
names=(r/'parts/files').read_text().splitlines()
print('GUI no-edit actual saved bytes',sum((r/('main-'+n[:-6]+'-noedit.solid')).read_bytes()==(r/('branch-'+n[:-6]+'-noedit.solid')).read_bytes() for n in names),'of',len(names))
