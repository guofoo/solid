from audit import *
groups={}
main=gridnames()
additional=sorted(p.parent.name for p in parts.glob('*/result.json') if p.parent.name not in main)
print(additional)
for group,cells in [('Properties',main),('Beyond the grid',additional)]:
 groups[group]=[r for n in cells for r in runone(n)]
groups['Row spacing']=[r for p in sorted(parts.glob('*/rows.json')) for r in json.loads(p.read_text())]
groups['Exact overlap']=[]
for p in sorted(parts.glob('*/loss.json')):
 folder=p.parent
 info=json.loads(p.read_text())
 axis=0 if 'RU' in folder.name else 1
 base=get(folder,'base')
 for i,entry in enumerate([info['before']]+info['entries']):
  s=get(folder,'after'+str(i)) if i else base
  points=coords(s)
  c={line['id']:line for line in s['curves']}
  filevalue=sum(points[c[n]['a']][axis] for n in s['outlines'][0]['curves'])/4
  assert float(entry['panel'][axis])==filevalue
  lost=[r for r in base['constraints'] if r not in s['constraints'] and r['type'] in ['length','coincident','point_on']]
  if i:
   assert lost and float(info['want'])==filevalue
   assert get(folder,'after1')==s
  groups['Exact overlap'].append(dict(cell=folder.name,attempt=i,file=number(filevalue),properties=entry['panel'][axis],bar=entry['bar'],wanted=info['want'],sort='other' if i else 'base',drivers=str(lost),pose=showpoints(s)))
groups['Slot Corners']=[]
lines=(root/'slotresults.txt').read_text().splitlines()
data=[json.loads(line)['trees'][0]['nodes'][0]['value'] for line in lines if line.startswith('{"trees"')]
for j,(what,want) in enumerate([('width','0,-8; 40,-8; 48,0 ~ 40,8; 0,8; -8,0 ~ 0,-8'),('length','0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6'),('shift','10,-6; 50,-6; 56,0 ~ 50,6; 10,6; 4,0 ~ 10,-6')]):
 folder=parts/('slot'+what)
 base=get(folder,'base')
 for i in range(4):
  s=get(folder,'after'+str(i)) if i else base
  assert s['constraints']==base['constraints']
  xy=coords(s)
  x=number(xy[5][0])
  assert x in ('40','50','60')
  assert showpoints(s)==[[0,-6],[float(x),-6],[float(x),6],[0,6],[float(x),0],[0,0],[0,0]]
  filevalue=f'0,-6; {x},-6; {int(x)+6},0 ~ {x},6; 0,6; -6,0 ~ 0,-6'
  assert filevalue==data[4*j+i]
  bar=[line.split('] ',1)[1] for line in lines if line.startswith(what+' ')][i-1] if i else 'Selected Line 1'
  groups['Slot Corners'].append(dict(cell=folder.name,attempt=i,file=filevalue,properties=data[4*j+i],bar=bar,wanted=want,sort=('reached' if filevalue==want else 'silent' if bar=='Updated outline' else 'said') if i else 'base'))
union=[]
for name,rows in groups.items():
 for row in rows:row['group']=name
 union.extend(rows)
 print(name,len([r for r in rows if r['attempt']==1]))
 for i in [1,2,3]:
  subset=[r for r in rows if r['attempt']==i]
  print(i,collections.Counter(r['sort'] for r in subset))
  if i==1 and name=='Beyond the grid':
   for r in subset:print(r['cell'],r['sort'],r['file'],r['bar'])
print('ALL')
for i in [1,2,3]:
 subset=[r for r in union if r['attempt']==i]
 print(i,len(subset),collections.Counter(r['sort'] for r in subset))
print('residual',max(r.get('error',0) for r in union))
header='group cell attempt wanted file properties sort bar panel moved resized drivers error pose'.split()
writecsv('all.csv',[{k:r.get(k,'') for k in header} for r in union])
trials=[]
for p in sorted(parts.glob('dim*/*trial.json')):
 folder=p.parent
 trial=json.loads(p.read_text())
 name=folder.name
 if name in ['dim-K-along','dim-K-origin','dim-K-on','dim-K-converted','dim-K-full']:continue
 base=get(folder,'base')
 result={'control':name,'wanted':trial['target'],'place':trial['added']['bar'],'changed':'','deleted':'','moved':'','radii':'','points':'','max_after_delete':''}
 if 'set' in trial:
  s=get(folder,'set')
  d=get(folder,'deleted')
  check(s,base)
  check(d,base)
  assert d['constraints']==base['constraints'],name
  assert trial['maxchange']<1e-6
  result.update(changed=trial['set']['bar'],deleted=trial['deleted']['bar'],moved=','.join(str(k) for k,v in coords(base).items() if math.dist(v,coords(s)[k])>=1e-6),points='; '.join(pair(coords(s)[p]) for p in coords(base)),radii=[c['radius'] for c in s['curves'] if 'radius' in c],max_after_delete=trial['maxchange'])
  assert [c.get('radius') for c in d['curves']]==[c.get('radius') for c in base['curves']] or d['curves'][0]['radius']==s['curves'][0]['radius']
 else:
  refused=get(folder,'refusal')
  assert base['constraints']==refused['constraints'] and coords(base)==coords(refused),name
 trials.append(result)
print('controls',len(trials),sum(bool(r['changed']) for r in trials))
writecsv('dimensions.csv',trials)
records=(root/'processes.txt').read_text().splitlines()
assert len(records)%3==0
for a,b,c in zip(records[0::3],records[1::3],records[2::3]):
 assert a.split()[1]==b.split()[1]==c.split()[1] and b.startswith('quit') and c.startswith('gone') and c.split()[2]=='0' and 'pgrep' in c
print(len(records)//3,'windows',collections.Counter(line.split(' ',2)[2] for line in records[1::3]))
