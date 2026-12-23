from pathlib import Path
import struct,ast,collections,csv
d=Path(__file__).parent
c=collections.Counter()
def parse(s):
 return [struct.unpack('>d',int(i).to_bytes(8,'big'))[0] for i in ast.literal_eval(s[s.index('['):s.index(']')+1])]
with (d/'Kchanges.tsv').open('w') as f:
 print('file','item','route','field','old','new','difference',sep='\t',file=f)
 for row in csv.DictReader((d/'Kroots-delta.tsv').open(),delimiter='\t'):
  old,new=row['before'],row['after']
  if 'missing' in (old,new):continue
  if 'reason' in row['changed'] or 'route' in row['changed']:
   print('route/reason',row['file'],old[:45],new[:45])
   print(row['file'],row['item'],row['route'],'route/reason',old,new,'-',sep='\t',file=f)
  if old.startswith(('error','missing')) or new.startswith(('error','missing')):continue
  for k,a,b in zip('V dV A dA X Y Z dC'.split(),parse(old),parse(new)):
   if a==b:continue
   print(row['file'],row['item'],row['route'],k,a,b,b-a,sep='\t',file=f)
   c[k]=max(c[k],abs(b-a))
print('largest',c)
