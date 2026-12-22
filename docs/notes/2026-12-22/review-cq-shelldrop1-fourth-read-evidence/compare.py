from summary import *
def matrix(base):
 out=[]
 for side in ['before','after']:
  tab={}
  for tag in ['BUILT','ERR','ROW','REJECT','ARC']:
   for rr in rows(base+'_'+side,tag):
    r=list(rr)
    key='_'.join(r[:3]) if tag=='ARC' else r[0]
    val=r[3:] if tag=='ARC' else r[1:]
    if tag in ('REJECT','ERR'):val=['refused']+val
    if tag=='BUILT':val=val[:-1]
    if key in tab: print('dupe',key)
    tab[key]=val
  out.append(tab)
 a,b=out;keys=set(a)|set(b);print(base,len(a),len(b),len(keys),collections.Counter(t[0] for t in b.values()))
 changes=[]
 for key in sorted(keys):
  orig=a.get(key,['missing']);trial=b.get(key,['missing'])
  changes.append([key,orig[0],trial[0],orig[-1],trial[-1],orig[0]!=trial[0],orig[-1]!=trial[-1],orig==trial])
  if orig!=trial:print('changed',key,orig[0],trial[0],orig[-1],trial[-1])
 save(base+'_compare','case before after reason0 reason1 route_changed words_changed identical',changes)
def why(name):
 key='';r=[]
 for l in (D/(name+'.log')).read_text().splitlines():
  t=l.split(' ... ')[-1]
  if t.startswith(('BEGIN ','CELL\t','BEGIN\t','STOCK ')) and not t.startswith('STOCK'):key=t[5:].strip().replace('\t','_')
  if t.startswith('WORDS\t'):
   _,a,b=t.split('\t')
   r.append([key,a,b,(a=='Ok(None)')!=(b=='Ok(None)'),a!=b])
 save(name+'_words','case restored trial move change',r)
 print('isolation',len(r),sum(t[-2] for t in r),sum(t[-1] for t in r),collections.Counter(t[0] for t in r if t[-1]))
def sweepcompare():
 for pre in ['sweep','bracket']:
  if not (D/(pre+'_before.log')).exists():continue
  tables=[]
  for side in ['before','after']:
   name=pre+'_'+side
   bounds={tuple(r[:2]):r[2:] for r in rows(name,'BOUNDS')}
   out=[];table={}
   for row in rows(name,'SW'):
    axis,p,e,v,a,dv,da,sv,show,areas,reason=row
    val,err,aa,ee=bounds.get((axis,p),['nan']*4)
    line=[*row,val,aa,float(v)-3314.982917698135,abs(float(v)-3314.982917698135)>float(dv),float(val)-3314.982917698135,abs(float(val)-3314.982917698135)>float(dv)]
    table[axis,p]=line;out.append(line)
   save(name,'axis p exact V A doubtV doubtA stepV showV areaZ reason correctedV correctedA raw_delta raw_outside shown_delta shown_outside',out)
   tables.append(table)
   if pre=='sweep':
    for j in range(3):
     group=[r for r in out if int(r[0])==j]
     print(name,j,'exact', [int(float(r[1])) for r in group if r[2]=='true'],'bad',[int(float(r[1])) for r in group if r[-3]])
   else:print('refine',name,[r[1] for r in out if r[-1]],'rawdiff',[r[1] for r in out if r[-3]!=r[-1]])
  a,b=tables
  for k in a:
   if k in b and a[k][2]!=b[k][2]:print('move',k,a[k][2],b[k][2])
if __name__=='__main__':
 for b in ['prior','default','extra','chord0.2','chord0.01','special']:
  if (D/(b+'_before.log')).exists() and (D/(b+'_after.log')).exists():matrix(b);why(b+'_after')
 sweepcompare()
