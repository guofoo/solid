import sys,os,csv,collections
from hand import hand
from pathlib import Path
D=Path(__file__).parent
os.chdir(D)
def load(*names):
 rows={}
 for name in names:
  for s in Path(name+'.log').read_text().splitlines():
   r=s.split('\t')
   if len(r)<6:print("skip",s[:80]);continue
   key=tuple(r[:5])
   assert key not in rows,key
   rows[key]=r[5:]
 return rows
def blocked(r):
 if r[0] not in ['tri','exact']:return '-'
 return 'shut' if '9' in r[9].split(',') else 'clear' if set(r[9])<=set('0,') else 'mixed'
def stats(rows,name):
 header='stock pick t X Y handV handA sumMouth state rawV rawA V dV A dA readV readA blocked depth words insideV insideA check'.split()
 count=collections.defaultdict(collections.Counter)
 with open(name+'.tsv','w') as f:
  def emit(*args):print(*args,sep='\t',file=f)
  emit(*header)
  for key,r in rows.items():
   k,o,t,x,y=key
   v,a,m=hand(k,o,float(t))
   c=count[k];c[r[0]]+=1
   z=blocked(r)
   if z=='-':emit(*key,v,a,m,r[0],*['-']*10,r[1] if len(r)>1 else '-', '-', '-', '-');continue
   iv=abs(float(r[3])-v)<=float(r[4]);ia=abs(float(r[5])-a)<=float(r[6])
   emit(*key,v,a,m,*r,iv,ia,z)
   c[z]+=1;c['Vout']+=not iv;c['Aout']+=not ia;c['either']+=not(iv and ia);c['shutVout']+=z=='shut' and not iv;c['shutBothIn']+=z=='shut' and iv and ia
   c['clearVout']+=z=='clear' and not iv
   c['clearAout']+=z=='clear' and not ia
   c['wouldShut']+=m==0 or (k=='lip' and o=='both' and t=='1')
 print(name,len(rows))
 count['sum']=sum(count.values(),collections.Counter())
 cols="exact tri refused doc panic clear mixed shut Vout Aout either shutVout shutBothIn clearVout clearAout wouldShut".split()
 print('stock',*cols)
 for k,c in count.items():print(k,*(c[v] for v in cols))
def sketch(rows):
 last=None
 for (k,o,t,x,y),r in rows.items():
  p=max(abs(float(x)),abs(float(y)))
  if (k,p)!=last:print('\n',k,p,end=' ');last=(k,p)
  print({'clear':'O' if r[0]=='tri' else 'E','shut':'X','mixed':'m','-':'-' if r[0]=='refused' else '?'}[blocked(r)],end='')
 print()
if __name__=='__main__':
 if sys.argv[1]=='map':sketch(load(*sys.argv[2:]))
 else:stats(load(*sys.argv[2:]),sys.argv[1])
