from analyze import *
for tree in sys.argv[1:]:
 for group in ['band','width']:
  rows=list(csv.DictReader(open(S/(group+'.tsv')),delimiter='\t'))
  fit=[r for r in rows if r['kind']=='fit' and r['tree']==tree]
  exact=[r for r in fit if r['route']=='exact']
  bad=[r for r in fit if r['covered']=='no']
  print(tree,group,'fit',len(fit),'exact',len(exact),'missed',len(bad))
  if bad:print('worst',sorted([(abs(float(r['delta'])),r['case'],r['doubt'],r['unmeasured']) for r in bad],reverse=True)[:3])
  print('words',collections.Counter(r['sentence'] for r in fit if r['route']!='exact').most_common(5))
