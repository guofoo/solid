import sys,os
sys.path.insert(0,os.environ['F'])
from table import *
z=list(read('../round3b_finish.tsv'));old=list(read('selection.tsv'))
loss={tuple(x[k]for k in 'group deg shape r size f'.split()):x for x in read('../round3_loss.tsv') if x['route']=='new'}
assert len(z)==150
def fmt(n):return ('%.3f'%n).rstrip('0').rstrip('.')if n!=0 else '0'
for row in z:
 x=old[int(row['id'])-1]
 row['volume_text']=row['area_text']=row['centre_text']=row['raw_removed_over_hand']=''
 if row['answer']=='refused':
  assert row['sentence']==f"The {x['f']} mm fillet did not change one of the selected edges."
  continue
 assert float(row['raw_volume'])==float(x['raw'])
 for k,word in zip('vac',['volume','area','centre']):
  vals=ast.literal_eval(row[k+'shown'])
  row[word+'_text']=', '.join('—' if name in row['unavailable']else fmt(num)for num,name in zip(vals,'xyz' if k=='c' else k))
 if row['cohort']=='partial miss':row['raw_removed_over_hand']=loss[tuple(x[k]for k in 'group deg shape r size f'.split())]['fraction']
write('../round3b_finish.tsv',z)
print('counts',Counter((x['route'],x['answer'])for x in z))
a=[]
for v in ['main','head']:
 for s in P(v+'/fixture.tsv').read_text().splitlines():
  row=s.split('\t')
  a.append(dict(version=v,**dict(zip('label shown_V shown_A shown_C raw_V raw_A raw_C err_V err_A err_C'.split(),row))))
write('../round3b_class.tsv',a)
print('cases',len(a))
