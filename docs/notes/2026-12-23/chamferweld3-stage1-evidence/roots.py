from pathlib import Path
import collections,sys,csv
D=Path(__file__).parent
def index(tag):
 return [r for r in csv.reader((D/(tag+'.index')).open(),delimiter='\t')]
def vals(tag):
 return {(i,route):v for i,route,*v in csv.reader((D/(tag+'.data')).open(),delimiter='\t')}
ref=vals('roots')
rows=index('roots')
print(len(rows),'rows',len(set(r[0] for r in rows)),'files',sum(r[-1]!='-' for r in rows),'body roots',len(ref),'builds')
for tag in sys.argv[1:]:
 assert index(tag)==rows
 trial=vals(tag)
 count=collections.Counter()
 with (D/(tag+'-delta.tsv')).open('w') as delta,(D/(tag+'-all.tsv')).open('w') as full:
  for fp in (delta,full):print('file','item','recipe','route','before','after','changed',sep='\t',file=fp)
  for path,item,i in rows:
   if i=='-':continue
   for r in ['final','mesh']:
    before=ref.get((i,r),['missing']);after=trial.get((i,r),['missing'])
    count[r,before[0],after[0]]+=1
    changes=[]
    if before!=after:
     if before[0]!=after[0]:changes.append('route')
     if before[0]!='error' and before[0]!='missing' and after[0]!='error' and after[0]!='missing':
      from ast import literal_eval
      changes+= [label for label,x,y in zip('V dV A dA X Y Z dC'.split(),literal_eval(before[1]),literal_eval(after[1])) if x!=y]
     if before[-1]!=after[-1]:changes.append('reason')
     count[r,'changed']+=1
    for fp in ([delta,full] if before!=after else [full]):
     print(path,item,i,r,' '.join(before),' '.join(after),','.join(changes),sep='\t',file=fp)
 print(tag,len(trial),count)
