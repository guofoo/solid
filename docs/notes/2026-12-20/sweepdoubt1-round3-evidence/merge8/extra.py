from table import *
def absent(x):
 s=float(x['ce'])
 d=10**ceil(log10(2*s))if s>0 else 0.
 return ''.join(k for k,t in zip('xyz',ast.literal_eval(x['axes']))if d>=t)+''.join(k for k in 'va'if ast.literal_eval(str(x[k+'shown']))[0]<.0005)
for g in ['short','thin']:
 a=list(read('head/'+g+'.tsv'));b=list(read('final/'+g+'.tsv'))
 assert len(a)==len(b)
 print(g,len(a),Counter(k for x,y in zip(a,b)for k in x if x[k]!=y[k]))
 z=[calc(x)for x in b]
 for x in z:x['missing']=absent(x)
 if g=='thin':write('../round3_thin.tsv',z)
 for name in sorted(set(x['group']for x in z)):
  m=[x for x in z if x['group']==name and x['route']=='new']
  print(name,len(m),*[tuple(sum(x[q+u+'_out']for x in m)for u in ['estimate','half','step'])for q in 'vac'],Counter(x['missing']for x in m))
for f in ['about','controls']:
 x=list(read('main/'+f+'.tsv'));y=list(read('final/'+f+'.tsv'))
 print(f,len(x),len(y),Counter(t.get('state',t.get('bytes'))for t in x),Counter(k for a,b in zip(x,y)for k in a if a[k]!=b[k]))
 out=[]
 for a,b in zip(x,y):out.append({**{'main_'+k:v for k,v in a.items()},**{'merged_'+k:v for k,v in b.items()},'changed':a!=b})
 write('../round3_'+f+'.tsv',out)
m=[x for x in read('../round3_later.tsv')if x['option']=='final']
print(Counter(x['state'] for x in m),Counter(x['op']for x in m if x['figure_change']=='True'))
print('bytes',len(list(P('final/saved').iterdir())),len(list(P('head/saved').iterdir())))
print('tracked',len(P('final/inventory.tsv').read_text().splitlines()))
