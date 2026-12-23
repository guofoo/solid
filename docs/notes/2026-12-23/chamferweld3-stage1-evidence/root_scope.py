from pathlib import Path
import collections,csv
p=Path(__file__).parent
def idx(name):
 return list(csv.reader((p/(name+'.index')).open(),delimiter='\t'))
def data(name):
 return {(x,y):r for x,y,*r in csv.reader((p/(name+'.data')).open(),delimiter='\t')}
ref=data('roots');test=data('Oroots')
assert idx('roots')==idx('Oroots')
marked=set((p/'Oroots.marked').read_text().splitlines())
print(len(marked),'Chamfer recipes',len(test),'builds')
counts=collections.Counter()
with (p/'ordinary-roots.tsv').open('w') as f:
 print('path','root','recipe','route','status','before','after',file=f,sep='\t')
 for name,it,i in idx('roots'):
  if i=='-':continue
  for mode in ('final','mesh'):
   k=i,mode
   status='no Chamfer' if i not in marked else 'missing' if k not in test else 'same' if ref[k]==test[k] else 'changed'
   print(name,it,i,mode,status,' '.join(ref[k]),' '.join(test.get(k,[])),file=f,sep='\t')
   counts[status,mode]+=1
print(counts)
