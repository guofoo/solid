from table import *
def vis(x):
 e=float(x['ce']);s=10**ceil(log10(2*e))if e>0 else 0
 span=ast.literal_eval(x['axes'])
 hide=''.join(k for k in 'va'if ast.literal_eval(str(x[k+'shown']))[0]<.0005)
 if 'v'in hide:hide+='xyz'
 else:hide+=''.join(k for k,t in zip('xyz',span)if s>=t)
 x['missing']=hide
 for q,keys in [('v','v'),('a','a'),('c','xyz')]:
  shown=ast.literal_eval(str(x[q+'shown']))
  hand=[float(x[k])for k in {'a':['area'],'v':['volume'],'c':['x','y','z']}[q]]
  valid=[abs(y-z)for k,y,z in zip(keys,shown,hand)if k not in hide]
  x[q+'half_visible']=int(max(valid,default=0)>float(x[q+'step'])/2)
  x[q+'step_visible']=int(max(valid,default=0)>float(x[q+'step']))
 return x
cases=[vis(x)for x in read('../round3_measures.tsv')if x['option']=='final']+[vis(dict(option='final',**x,raw_same=True,written_changed=False))for x in read('../round3_thin.tsv')]
write('../round3_readable.tsv',cases)
def stats(label,v):
 print(label,len(v),Counter(x['missing']for x in v),*[tuple(sum(x[q+u+'_visible']for x in v) for u in ['half','step']) for q in 'vac'])
for g in ('single','chain','class','line','thin'):
 stats(g,[x for x in cases if x['group']==g and x['route']=='new'])
for i in '01234':
 z=[vis(x) for x in read('../round3_finish.tsv') if x['route']=='new'and x['form']==i]
 stats(i,z)
