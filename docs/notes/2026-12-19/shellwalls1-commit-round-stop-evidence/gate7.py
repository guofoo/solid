import csv,collections
def rows(n):
 return {(x['group'],x['route'],x['id']):x for x in csv.DictReader(open('round1_'+n+'.tsv'),delimiter='\t')}
def ok(x):
 return x['V'] and all(abs(float(x['raw'+k])/float(x['hand'+k])-1)<=1e-6 for k in 'VA')
base=rows('base')
for n in ['base','a2','both']:
 data=rows(n)
 for group in ['class','old','track']:
  for r in ['new','for_command','mesh_only']:
   z=[(base[k],x) for k,x in data.items()if k[:2]==(group,r)]
   bad=[x['id']for b,x in z if ok(b) and not ok(x)]
   fin=[x['id']for b,x in z if r=='new' and ok(b) and any(b[k]!=x[k]for k in ('state','V','A','stepV','stepA'))]
   off=[x['id']for b,x in z if ok(x) and x['rightStep']!='True']
   print(n,group,r,len(z),sum(bool(ok(x)) for b,x in z),*[sum(float(x['stepV'])>v*float(x[key]) for b,x in z if x['V'])for key in ('V','handV','rawV')for v in (.1,.5)],'bad',len(bad),bad[:4],len(fin),fin[:4],len(off),off[:4])
def save(name,data):
 with open(name+'.tsv','w')as f:
  w=csv.DictWriter(f,list(data[0]),delimiter='\t',lineterminator='\n')
  w.writeheader();w.writerows(data)
a=rows('a2')
c=rows('both')
changes=[]
for k,b in base.items():
 if not ok(b) or k[1]!='new': continue
 if not any(x[k][f]!=b[f]for x in (a,c) for f in ('V','A','state','stepV','stepA')):continue
 row={q:b[q]for q in 'group route id kind scale t c ratio open handV handA'.split()}
 for label,x in [('base',b),('a2',a[k]),('both',c[k])]:
  row.update({label+'_'+f:x[f]for f in 'state rawV V stepV rawA A stepA rightStep'.split()})
 changes.append(row)
save('stop7',[x for x in changes if x['base_rightStep']=='True'])
save('corrected7',[x for x in changes if x['base_rightStep']=='False'])
summary=[]
for n,z in [('base',base),('a2',a),('both',c)]:
 for r in ('new','for_command','mesh_only'):
  data=[x for k,x in z.items() if k[:2]==('class',r)]
  summary.append(dict(trial=n,route=r,count=len(data),right=sum(bool(ok(x))for x in data),refused=sum(not x['V']for x in data),overTenth=sum(float(x['stepV'])>float(x['handV'])/10 for x in data if x['V']),overHalf=sum(float(x['stepV'])>float(x['handV'])/2 for x in data if x['V']),regressedBody=sum(bool(ok(base[k])) and not ok(z[k]) for k in z if k[:2]==('class',r)),changedOutside=sum(bool(z[k]['V']) and z[k]['rightStep']!='True'and any(base[k][f]!=z[k][f]for f in ('V','A','state','stepV','stepA'))for k in z if k[:2]==('class',r))))
save('counts7',summary)
