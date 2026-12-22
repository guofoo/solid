from analyze import *
for tree in sys.argv[1:]:
 for g in ('band','width'):
  bad=collections.defaultdict(list)
  for r in parse(tree+'-'+g):
   if float(r[3])>0 and (g=='width' or float(r[0].split()[-1])<=float(r[1])) and (r[2]=='failed' or abs(float(r[3])-float(r[4]))>float(r[5])):
    bad[r[0].rsplit(' ',1)[0],r[2],r[10:14]].append((abs(float(r[3])-float(r[4])) if r[2]!='failed' else 0,r[0].split()[-1]))
  for k,v in bad.items():print(tree,g,k,len(v),max(v))
