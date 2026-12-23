from read import *
g=collections.defaultdict(collections.Counter)
for file in ['shell_flat','shell_documents','shell_walls']:
 rows=list(csv.DictReader(open('../s3/'+file+'.tsv'),delimiter='\t'))
 for r in rows:
  kind=r['key'].rsplit('-',1)[0]
  ct=g[(file,kind)]
  ct['rows']+=1
  if r['newExact']=='ERR':
   label=r['newReadV']
   if label.startswith("A picked face"):ct['covered']+=1
   elif label.startswith("The shell walls do not close"):ct['unclosed']+=1
   else:ct['otherRefusal']+=1
   continue
  ct['tri' if r['newExact']=='false' else 'exact']+=1
  for p in 'VA':
   if r['hand'+p] in ('','-'):continue
   v,h,d,b=map(float,[r['new'+p],r['hand'+p],r['newError'+p],r['newStep'+p]])
   ct['hand'+p]+=1
   if abs(v-h)>d+1e-8:
    print('outside',file,r['key'],p,h,v,d,b)
    ct['outside'+p]+=1
   if abs(round(v/b)*b-h)>b+1e-8:ct['stepMiss'+p]+=1
 print(file,sum((v for (p,k),v in g.items() if p==file),collections.Counter()))
write('archive',[dict(suite=p,test=k,**v)for (p,k),v in g.items()])
write('contacts',[dict(zip(['pair','boxOverlappingCoplanarPairs','commonVertexIncidences','aOnB','bOnA','plane','incidence'],l.rstrip('\n').split('\t')[1:])) for f in ('contactsL','contactsC') for l in open(f+'.log') if l.startswith('CONTACT')])
