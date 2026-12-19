from finishgroups import *
from collections import Counter
routes=dict(cases('ordinary.out'))
def reading(n,key):
 m=routes[n][key];r=m.get('read')
 return ('exact ' if r[0]=='true' else 'about ')+fmt(r[3:5])+' local '+fmt(round(x,3) for x in json.loads(r[5])) if r else 'refused '+str(m['error'])
def update():
 f=list(csv.reader(open('where.tsv'),delimiter='\t'))
 if f[0][-1]=='first':return
 f[0].extend(['ordinary V,A,xyz','first'])
 for row in f[1:]:
  n=row[0]
  if row[1]=='e':row[-1]=row[-1].split(' ordinary ')[0]
  row.extend([reading(n,'true') if row[1]=='e' else '-',s[n]['first']])
 with open('where.tsv','w') as out:
  for row in f:tsv(out,*row)
update()
labels=['pass','open inner surface','crease flip','wall drift','large class motion','missed wall cut','stock retained at final cut','double sheet at final cut']
fn=['-','cells::select -> boolean_of join','boolean::remove_slivers','classes::build_classes -> cut::KeyPool::positions','classes::build_classes -> cut::KeyPool::positions','cells::select -> boolean_of join','cells::select -> boolean_of join','classes::build_classes + cells::select -> boolean_of join']
base=['case','hand V','hand A','material V','material A','mesh read V,A,local xyz','hand local xyz','ordinary read','misses','first','tool V hand','tool signed V','tool residual mm','tool unmatched edges','result unmatched edges','over opening','reverse area','support check','wall min:max (-X,+X,-Z,+Z)']
def metrics(n):
 h=hand(n);x=s[n];a=x['r'];c=x['c'];r=x['read']
 return [n,h['V'],h['A'],r[1],r[2],reading(n,'false'),fmt([h['X'],h['Y'],0]),reading(n,'true'),fmt(x['steps']),x['first'],h['inner'],c['vol'],c['maxerr'],c['gap'],a['gap'],a['overlap'],a['rev'],a['why'],fmt(':'.join('%.9f'%p for p in a['ds'][str(j)]) if str(j) in a['ds'] else '-' for j in [0,1,4,5])]
def diagnostics(n,j):
 k='c' if j<=5 else 'd';a=cuts[n,k];b=motion[n,k]
 if j==1:p=next(u for u in a if int(u[3])>0)
 if j==2:p=a[max(range(len(b)),key=lambda i:abs(float(b[i][6])))]
 if j in (3,4):p=a[max(range(len(b)),key=lambda i:float(b[i][3]))]
 if j==5:p=next(u for u in a if int(u[4])>0)
 if j>=6:p=a[0]
 i=int(p[2])-1;z=b[i]
 delta=float(p[10])-(float(a[i-1][10]) if i else float(hand(n)['stock']))
 return [k,p[2],p[3],p[4],p[5],p[6],p[7],z[3],z[4],z[5],z[6],delta]
diag=['phase','signature cut (1 based)','edge imbalance incl collinear','conflicts','lone walls','joined open excluding seams','class refusals','max motion','from to','plane tol','largest single flip signed tetrahedron','signed V change']
with open('how_often.tsv','w') as f:
 tsv(f,'scan','id','signature',*base,*diag)
 for n,scan in bad.items():
  j=gid(n)
  tsv(f,*scan,j,labels[j],*metrics(n),*diagnostics(n,j))
with open('independent.tsv','w') as f:
 tsv(f,'reference','allowance mm','raw verdict','display verdict',*base)
 for n,x in s.items():
  tsv(f,'review failure' if n in bad else 'control' if n in selected else 'extra',x['r']['tol'],x['r']['why'],x['e']['why'] if x['e'] else 'refused by engine',*metrics(n))
pairs=[[],[('box_3K4000T0.11','box_3K1T0.11'),('flat_3K4000T0.49','flat_3K1T0.49')],[('flat_3K35T0.49','flat_3K35T0.51'),('flat_3K37T0.5','flat_3K37T0.49'),('flat_3K37T0.51','flat_3K37T0.49')],[('flat_2K47T0.05','flat_2K47T1.0'),('flat_2K75T0.05','flat_2K1T0.05'),('flat_3K72T0.15','flat_3K72T0.25')],[('box_3K300000T0.05','box_3K300000T0.051'),('flat_3K500100T0.0501','flat_3K500100T0.05')],[('flat_2K4000T0.05','flat_2K1T0.05'),('box_3K300000T0.0501','box_3K300000T0.051')],[('box_3K300000T0.055','box_3K300000T0.051')],[('box_3K416667T0.052','box_3K416667T0.055')]]
for j in range(1,8):
 with open('mechanism_%s.tsv'%j,'w') as f:
  tsv(f,'pair','change only','signature','function',*base,*diag)
  for i,(a,b) in enumerate(pairs[j],1):
   assert gid(a)==j and s[b]['first']=='-'
   for n in (a,b):
    tsv(f,i,'K' if hand(a)['t']==hand(b)['t'] else 't',labels[j] if n==a else 'pass',fn[j],*metrics(n),*(diagnostics(n,j) if n==a else ['-']*len(diag)))
with open('ours_or_theirs.tsv','w') as f:
 rows=list(csv.reader(open('reduced.tsv'),delimiter='\t'))
 tsv(f,'owner','first','signature','function','input','variation result',*rows[0])
 for row in sorted(rows[1:],key=lambda r:int(r[0])):
  j=int(row[0]);mode=row[4]
  effect='still wrong'
  if mode=='center' and j==2:effect='V and A agree'
  if mode=='reverse' and j in [1,2,3]:effect='improved but residual remains'
  tsv(f,'platform','c' if j<=5 else 'd',labels[j],fn[j],f'case{j}.in',effect,*row)
for n,x in s.items():assert routes[n]['false'].get('read',['-']*13)==x['read']
assert all(x['steps'] and x['e']['why']!='OK' for n,x in s.items() if n in bad)
assert all(s[n]['e']['why']=='OK' for n in selected if n not in bad)
for p in ['where','how_often','walls','independent','ours_or_theirs']+['mechanism_'+str(i) for i in range(1,8)]:
 rows=list(csv.reader(open(p+'.tsv'),delimiter='\t'));assert all(len(r)==len(rows[0]) for r in rows),p
 print(p,len(rows)-1)
print(Counter((gid(n),bad[n][0]) for n in bad))
print(Counter(('wrong' if x['steps'] else 'within' if x['e'] else 'refused',x['r']['why']=='OK') for n,x in s.items()))
print(Counter((k,'err' if 'error' in d else d['read'][0]) for n,a in routes.items() for k,d in a.items()))
