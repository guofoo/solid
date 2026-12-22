from finish import *
allcases=Counter()
for j in range(4):
 name='tangent'+str(j)
 begin=[r[0] for r in subset(name,'BEGIN')]
 end=[r[0] for r in subset(name,'END')]
 print(name,len(begin),len(end),len(set(begin)))
 assert Counter(begin)==Counter(end) and len(begin)==1008
 allcases.update(begin)
assert len(allcases)==4032
for row in out:
 if row[0]=='facade':
  st=(D/'facade.log').read_text()
  assert '(signal: 24)' in st
  assert 'test one_step_to_the_side ... ok' in st
  row[2]+=1
  row[4]+=1
 row.append(1 if row[0]=='facade' else 0)
save('runs','log exit passed failed_assertions ignored seconds aborted',out)
print('all tangent rows verified')
