from read import *
from collections import Counter,defaultdict
def family(key):
 k,*args=key.split()
 if k=='loft':return 'Loft'+args[4]+'-'+args[5]+'x'+args[6]
 if k=='grid':return 'legacy-'+args[0]
 if k=='cyl':return 'cylinder t'+args[-1]
 return k
def fmt(r):
 if r['state']=='refused':return
 for p in 'VAxyz':
  x=r[p];e=r['d'+(p if p in 'VA' else 'c')]
  b=step(e)
  v=math.copysign(math.floor(abs(x)/b+.5)*b,x) if b>.001 else round(x,6 if abs(x)<.0005 else 3)
  if p in 'VA' and v<=0:v='withheld'
  if p in 'xyz' and r['key'].startswith('cyl') and b>=(24 if p=='z' else 28):v='withheld'
  r['written'+p]=v
def verdict(r):
 if r['state']=='refused':
  if r['key'].startswith(('grid post both 8 ','grid L side','grid lip','draft M 3.0','shell_flat','shell_documents','DQ ','Pocket ')):return 'right refusal'
  return 'fits'
 if r['key'].startswith('grid lip ') and r.get('dV',0)>10:return 'fits'
 return 'right'
def catalogue(prefix):
 base=[]; programs=['Grid','Extra','Loft','Cyl','Covered']
 for p in programs:
  for r in load('main'+p):
   if r['key'].endswith('20 18'):continue
   if p=='Covered' and r['key'].startswith('grid '):continue
   r['origin']=p;r['family']=family(r['key']);r['base']=verdict(r);fmt(r)
   base.append(r)
 new={}
 for p in ['Extra','Loft','Cyl','Covered','Tracked','Grid']:
  n=prefix+p
  if not Path(n+'.log').exists() or prefix=='main' and p!='Tracked':continue
  rows=load(n)
  for r in rows:fmt(r)
  write(n,rows)
  if p=='Tracked':
   ct=Counter()
   for a,b in zip(load('mainTracked'),rows):
    fmt(a)
    for k in ['key','state','V','rawV','dV','writtenV','words']:
     if a[k]!=b[k]:ct[k]+=1
   print(prefix,'tracked',len(rows),ct)
  elif p=='Covered':
   print(prefix,'covered',Counter(r['words'][:15] for r in rows))
   if prefix!='main':new.update({r['key']:r for r in rows if not r['key'].startswith('grid ')})
  elif prefix!='main':
   new.update({r['key']:r for r in rows})
 table=[];gain=[]; groups=defaultdict(Counter)
 for r in base:
  key=r['key'];a=new.get(key,r)
  mode=key.split()[1] if key.startswith(('cyl','loft')) else 'M'
  line=dict(key=key,family=r['family'],mode=mode,base=r['base'],verdict=verdict(a),measured=key in new or prefix=='main',state=a['state'],words=a['words'],cpu=a['cpu'],wasCPU=r['cpu'])
  for k in ['route','outClosed','V','dV','A','dA','x','y','z','dc','outside','wrongStep']+[q+p for q in ('hand','step','written') for p in 'VAxyz']:line[k]=a.get(k,'')
  table.append(line);groups[mode,r['family']][line['verdict']]+=1
  if r['state']=='refused' and a['state']!='refused':gain.append(line)
 print(prefix,'measured',sum(r['measured'] for r in table),'total',len(table),'M',Counter(r['verdict'] for r in table if r['mode']=='M'),'all',Counter(r['verdict'] for r in table))
 print('outside',Counter((r['family'],r['outside'],r['wrongStep']) for r in table if r['outside'] or r['wrongStep']))
 for mode in ['M','N']:
  g=[r for r in gain if r['mode']==mode];print(mode,len(g),'cpu',sum(r['wasCPU'] for r in g),sum(r['cpu'] for r in g),Counter((r['outside'],r['wrongStep']) for r in g),Counter(p for r in g for p in 'VAxyz' if r['written'+p]=='withheld'))
 if gain:write(prefix+'-recovered',gain)
 write(prefix+'-class',table)
 write(prefix+'-counts',[dict(mode=m,family=k,right=c['right'],refused_rightly=c['right refusal'],fit=c['fits']) for (m,k),c in sorted(groups.items())])
for p in sys.argv[1:]:catalogue(p)
