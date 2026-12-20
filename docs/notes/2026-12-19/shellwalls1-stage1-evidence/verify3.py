from process import *
def no(k,rows):assert len(rows)==k
groups=['replay','class','reach']
for j in range(1,6):
 opts=[row for row in rows('stage1_options') if int(row['option'])==j]
 no(3,opts)
 for tab in groups:
  orig = reachdata() if tab=='reach' else load(tab)
  data = reachdata(j) if tab=='reach' else load(tab,j)
  if tab=='reach':
   assert (len(orig),len(data))==(327,327)
   print('unchanged reach',j,sum(x==y for x,y in zip(orig,data)))
   write(f'option{j}/stage1_reach.tsv',data)
  dif=collections.Counter()
  for a,b in zip(orig,data):
   if a['verdict']==b['verdict']=='right to a step':
    changed=tuple(k for k in ['V','A','C','size'] if a[k]!=b[k])
    if changed:dif[changed]+=1
   if a['verdict']=='walls missing' and b['offWritten']:assert set(b['offWritten'])<=set('XYZ,') or b['missing']
   if a['state']=='fail' and b['verdict']=='off outside its doubt':assert set(b['offWritten'])<=set('XYZ,')
  if dif:print('changes',j,tab,dif)
  opt=next(x for x in opts if x['table']==tab)
  if sum(dif.values())!=int(opt['right_changed_digits']):print('step only',j,tab,int(opt['right_changed_digits'])-sum(dif.values()))
for table,count in [('class',46296),('replay',81),('other',4855),('exact',790),('faces',10),('controls',219),('reach',327),('options',15)]:
 group=load(table)
 no(count,group)
 assert all(None not in d and None not in d.values() for d in group)
 if table in ('class','replay','controls'):
  assert len(set((r['id'],r['route']) for r in group))==len(group)
print('verified')
