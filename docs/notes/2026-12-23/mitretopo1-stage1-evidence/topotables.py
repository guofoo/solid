import csv,os,sys,math,re,collections as co
from pathlib import Path
P=Path(os.environ['P'])
E=P/'notes-t1/review-dt-mitrefall2-evidence'
def read(path):
 with path.open() as f:
  return list(csv.reader(f,delimiter='\t',quoting=csv.QUOTE_NONE))
def load(path):
 rows=read(path)
 return {tuple(r[:2]):dict(zip(rows[0],r)) for r in rows[1:]}
def save(file,rows):
 with (P/('t1-'+file+'.tsv')).open('w') as f:
  csv.writer(f,delimiter='\t',lineterminator='\n').writerows(rows)
def loadlog(tag):return read(P/('t1_'+('Cjoined' if tag=='Cclass' else tag)+'.err'))
def parse(tag):
 rows={}; cpu={}; prev={}
 for r in loadlog(tag):
  if not r:continue
  if r[0]=='MEAS':prev[r[1]]=r
  if r[0]=='COST':cpu[r[1]]=r[2:]
  if r[0] not in ('CELL','DT'):continue
  n,k=r[1:3]
  if r[0]=='CELL':
   g='matrix'; test='outward' if n.startswith('draft-') else 'inward' if n.startswith('draft') else 'reviewed_corners' if n.startswith('f') else 'loft_and_wedge'
  else:
   g='notch_extra' if n.startswith('notch') and '_open' not in n else 'item4' if '_w' in n else 'item2'
   test='probe_'+g
  m=prev[test]
  assert m[2]==k and m[4]==r[6 if g=='matrix' else 4],(m,r)
  rows[g,n,k]=(m[3],m[4:11]+[m[13]],r)
 assert len(rows)==1284 and len(cpu)==20,(tag,len(rows),len(cpu))
 return rows,cpu
def notch(n):
 deg,w,kind=re.fullmatch(r'notch(\d+)_w([.\d]+)_(.*)',n).groups()
 m=math.tan(math.radians(float(deg)/2)); t=float(w)
 count=0 if kind=='side' else int(kind[-1])
 def skin(u):
  width=60-2*u; depth=60-u*(2 if count else 1)
  a=22*m+u*(math.hypot(1,m)-m); b=max(0,a-depth*m)
  l=min(depth,a/m)
  area=width*depth-(a+b)*l
  per=2*(width+depth-a-b+l*math.hypot(1,m))
  h=30-u*(2-count)
  return area*h,2*area+per*h,area*count if count else h*(width-2*b)
 v,a,_=skin(0); iv,ia,o=skin(t)
 return v-iv,a+ia-2*o,v
def extras(n):
 if n.startswith('notch'):return notch(n)
 t=float(n.split('_w')[-1]); loss=2-math.sqrt(2)
 def skin(u):
  if n[0] in 'LTU':
   w,d,l,narm={'L':(60,24,36,1),'T':(80,24,40,1),'U':(80,24,36,2)}[n[0]]
   w-=2*u; d-=2*u; aw=max(0,16-2*u)
   area=w*d+narm*l*aw
   per=2*(w+d+(narm*l if aw else 0))
   c=max(0,2-loss*u);h=30-u
   lengths={'L':[d,aw],'T':[d,d],'U':[aw,aw]}[n[0]][:int(n[2])]
   return area*h-c*c*sum(lengths)/2,2*area+per*h-sum(c*c+loss*c*b for b in lengths),area
  if n.startswith('plate'):
   w,d,h=120-2*u,80-2*u,16-u
   p=30+2*u; l=max(0,8-2*u); k=1/3; s=math.hypot(1,k)
   r=12-u*(k+s-1) if l else 0; b=r/k
   return w*d*h-8*p*p+l*b*r/2,2*(w*d+h*(w+d))+4*p*8+b*r+(r+b*(s-1))*l,w*d
  k=math.tan(math.radians(5))
  w,d,i,j,y,num,bw={'stepped':(100,60,0,1/3,0,1,16),'mirror':(100,60,1/3,1/3,0,2,16),'loft':(100,80,1/3,1/3,8/30,1,16),'pattern':(160,100,k,k,k,3,12)}[n.split('_')[0]]
  sx=math.hypot(1,i)+math.hypot(1,j); sy=math.hypot(1,y)
  x0=w-u*sx; y0=d-2*u*sy; h=30-u; x1=x0-h*(i+j); y1=y0-2*y*h
  a,b=(bw-2*u,8-2*u) if u<4 else (0,0)
  return h*(x0*y0+(x0+x1)*(y0+y1)+x1*y1)/6+num*a*b*12,x0*y0+x1*y1+h*((y0+y1)*sx/2+(x0+x1)*sy)+num*24*(a+b),x0*y0
 v,a,_=skin(0); iv,ia,o=skin(t)
 return v-iv,a+ia-2*o,v
def classify(n):
 if 'flush' in n:return 'flush filled' if float(n.split('_')[-1])>=4 else 'flush split'
 if n.startswith('f7'):return 'bevel below tolerance'
 if n.startswith('f8'):return 'concurrent apex'
 if n.startswith('f6'):return 'boss bevel gone'
 if n.startswith('notch'):return 'notch separates'
 if n=='U_1chamfer_w4':return 'local bevel gone'
 if n[0] in 'LTU':return 'arms fill after bevel' 
 if n.startswith('plate'):return 'sloping rib fills'
 if 'equal_open' in n:return 'opening closes'
 if 'neck' in n or n.startswith('f5'):return 'pockets meet + rib fills' if float(n.split('_')[-1])>=4 else 'pockets meet'
 if 'island' in n:return 'island fills'
 if n.startswith(('wedge_one','wedge_touch','stepped_one_draft','mirror_draft')):return 'one-axis slope and filled boss'
 if 'four' in n or n.startswith('f3'):return 'partly filled group' if float(n.split('_')[-1])<4 else 'group fills'
 return 'rib or bosses fill'
def outer(n):
 if n.startswith('f'):
  if n.startswith('f8_pyramid'):return 60*60*10+40**3/6
  k=0 if n.startswith(('f6','f7')) else -.03 if n.startswith('f4_out') else .03
  return 40*(80*60-140*k*40+4*k*k*1600/3)+{'f1':4608,'f2':6144,'f3':3136,'f4':2880,'f5':-576,'f6':4600,'f7':(2880 if 'rib' in n else -4608)-20,'f8':4800}[n[:2]]
 a,b=n.split('_')[:2]
 x,y=(.2,.175) if a=='loft' else (.25,0) if a=='wedge' else [math.tan(math.radians(float(a[5:])))]*2
 return 40*(160*140-(160*y+140*x)*40+4*x*y*1600/3)+dict(one=1536,touch=2304,equal=2688,neck=1536-2880,four=1536+256+1008-1764,island=1152-80*54*16,flush=1920)[b]
fields='route rawV rawA shownV shownA stepV stepA refusal'.split()
def result(h,r):
 if r[0] in ['refused','unknown']:return r[0]
 return 'inside' if all(abs(float(r[i+3])-h[i])<=float(r[i+5])+1e-9 for i in range(2) if r[i+3]!='-') else 'outside'
def raw(h,r):
 if r[0] in ['refused','unknown']:return r[0]
 return 'match' if all(abs(float(r[i+1])-h[i])<1e-5 for i in range(2) if r[i+1]!='-') else 'miss'
def old(r):return [r.get(k,'-') for k in fields]
def counts(rs,opts):return [rs.count(y) for y in opts]
tags=sys.argv[1:]
def tables(tags):
 base,cost=parse('base')
 new={};cs={'M':cost}
 for tag in tags:new[tag],cs[tag]=parse(tag+'class')
 matrix=load(P/'m2-class.tsv');ero=load(P/'m2-noB.tsv')
 main={g:load(E/(g+'_main.tsv')) for g in ('item2','item4','notch_extra')}
 titles=['source','name','entry','class','line','stockV','handV','handA','was475','protected','named','covered']
 head=titles+['old_'+x for x in fields+['end','raw']]+[a+'_'+x for a in ['M']+tags for x in ['trace']+fields+['end','raw']]
 rows=[]
 for (g,n,k),(trace,reading,r) in sorted(base.items()):
  if g in ['matrix','item2']:
   x=matrix[n,k];h=[float(x['handV']),float(x['handA'])];vol=outer(n)
   if g=='matrix':
    assert x['route']==reading[0]
    o=old(ero[n,k]) if (n,k) in ero else ['unknown']+['-']*7
   else:o=old(main[g][n,k])
  else:
   v,a,vol=extras(n); h=[v,a];o=old(main[g][n,k])
   assert float(r[3])==0 or abs(v-float(r[3]))<1e-6,(n,v,r[3])
  refused=reading[0]=='refused'; pre=result(h,o)
  is475=g=='matrix' and refused and pre in ['inside','outside']
  protected=refused and pre=='outside'
  name=(n in ['wedge_one_4.05','wedge_touch_4','wedge_touch_4.05'] and g=='matrix') or (g=='item4' and n.endswith(('w8.5','draft_w4.5','mirror_draft_boss_w4.5')))
  row=[g,n,k,classify(n) if refused else 'existing build',trace,vol,*h,int(is475),int(protected),int(name),int('equal_open' in n and refused),*o,pre,raw(h,o)]
  for tag,tab in [('M',base)]+list(new.items()):
   tr,b,_=tab[g,n,k]
   row.extend([tr,*b,result(h,b),raw(h,b)])
  rows.append(dict(zip(head,row)))
 for title,subset in [('all',rows),('declines',[r for r in rows if r['M_end']=='refused']),('named',[r for r in rows if r['named']]),('protected',[r for r in rows if r['protected']]),('outside',[r for r in rows if any(r[t+'_end']=='outside' for t in tags)])]:
  save(title,[head]+[list(r.values()) for r in subset])
 summary=[]; examples=[]
 for g in ['matrix','475','item2','item4','notch_extra','named','protected','all']:
  group=[r for r in rows if (g=='all' or g==r['source'] or g=='475' and r['was475'] or g in ['named','protected'] and r[g])]
  for c in ['total']+sorted({r['class'] for r in group}):
   part=[r for r in group if c=='total' or r['class']==c]
   if g=='all' and c not in ('total','existing build'):examples.append(min(part,key=lambda r:r['stockV']))
   ends=['inside','outside','refused','unknown']
   nums=[g,c,len(part)]+counts([r['line'] for r in part],['L227','L280','L283'])+counts([r['old_end'] for r in part],ends)+counts([r['old_raw'] for r in part],['match','miss'])
   for tag in ['M']+tags:nums+=counts([r[tag+'_end'] for r in part],ends[:3])+counts([r[tag+'_raw'] for r in part],['miss'])
   if c=='total': print(*nums)
   summary.append(nums)
 save('classes',[['group','class','n','L227','L280','L283','old_in','old_out','old_ref','unknown','rawmatch','rawmiss']+[t+'_'+a for t in ['M']+tags for a in ['in','out','ref','rawmiss']]]+summary)
 save('examples',[head]+[list(r.values()) for r in examples])
 save('cost',[['case']+[t+'_'+f for t in cs for f in ['route','cpu5','cpu','rawV']]]+[[n]+sum([v[n] for v in cs.values()],[]) for n in cost])
 for tag,v in cs.items():print('cpu',tag,sum(float(a[1]) for a in v.values())/100)
 for t in tags:
  print('changed successful',t,sum(any(r['M_'+k]!=r[t+'_'+k] for k in fields) for r in rows if r['M_end']!='refused'))
  print('rescued raw miss',t,co.Counter(r['class'] for r in rows if r['M_end']=='refused' and r[t+'_raw']=='miss'))
if tags[0]=='pairs':
 for tag in tags[1:]:
  current={}
  for group,suffix in [('engine','eng'),('model','model')]:
   c=co.Counter()
   for r in loadlog(tag+suffix):
    if r and r[0]=='MEAS':
     key=r[1];c[key]+=1
     last=('track' if key=='tracked_shells' else group,key,str(c[key]))
     current[last]=r[2:3]+r[4:]
    if r and r[0]=='TRACK':current[last][0]+=' '+r[1]+'#'+r[2]
  oldp=read(P/'m2-paired.tsv')
  pairs=[];diff=[]
  for r in oldp[1:]:
   now=current.pop(tuple(r[:3]),['missing']*11)
   pair=r[:3]+r[14:]+now
   pairs.append(pair)
   if r[14:]!=now:diff.append(pair)
  print(tag,len(pairs),len(diff),len(current),co.Counter(r[0] for r in diff))
  save(tag+'-pairs',[oldp[0]]+pairs);save(tag+'-diff',[oldp[0]]+diff)
  save(tag+'-extra',[[*key,*r] for key,r in current.items()])
else:tables(tags)
