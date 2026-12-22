from analyze import *
for g in ['band','width']:
 rows=list(csv.DictReader(open(S/(g+'.tsv')),delimiter='\t'))
 base={r['case']:r for r in rows if r['tree']=='base'}
 for tree in dict.fromkeys(r['tree'] for r in rows):
  orders=[('fit',lambda r:r['kind']=='fit'),('over',lambda r:r['kind']=='over')]
  if g=='band':orders.extend([('primary-fit',lambda r:r['kind']=='fit' and r['case'].split()[2:5]==['200','20','1.5']),('primary-over',lambda r:r['kind']=='over' and r['case'].split()[2:5]==['200','20','1.5'])])
  else:orders.append(('original',lambda r:r['kind']=='fit' and not r['case'].startswith('reopen')))
  for name,ok in orders:
   subset=[r for r in rows if r['tree']==tree and ok(r)]
   print(g,tree,name,len(subset),collections.Counter(r['route'] for r in subset),collections.Counter(r['covered'] for r in subset),collections.Counter((base[r['case']]['route'],r['route']) for r in subset if base[r['case']]['route']!=r['route']))
   if name=='primary-fit' or name=='original':
    print('miss topology',collections.Counter((r['faces'],r['edges'],r['vertices'],r['unmeasured']) for r in subset if r['covered']=='no'))
    print('bad to',collections.Counter((r['route'],r['covered']) for r in subset if base[r['case']]['covered']=='no'))
    print('changed figure',sum(r['written']!=base[r['case']]['written'] for r in subset))
