import csv,collections,sys,pathlib
p=pathlib.Path(__file__).parent
allrows=list(csv.DictReader(open(p/(sys.argv[1]+'.tsv')),delimiter='\t'))
groups=[[r for r in allrows[:522] if r['op']==op and r['pre']!='cylinder' and r['id']!='named'] for op in 'CF']+[[r for r in allrows[:522] if r['pre']=='cylinder'],allrows[522:]]
for g in groups:
 print(len(g),collections.Counter(r['route'] for r in g))
 print(collections.Counter(r['classV'] for r in g),collections.Counter(r['classA'] for r in g))
 print(''.join({'exact':'E','refused':'-','forced':'P','L2':'2','L4':'4','filletMesh':'M'}[r['route']] for r in g))
 print(''.join('B' if r['insideV']==r['insideA']=='False' else 'v' if r['insideV']=='False' else 'a' if r['insideA']=='False' else '.' for r in g))
print([r['id'] for r in allrows[:522] if r['route']=='L4'])
print([r['id'] for r in allrows[:522] if r['route']=='L2' and r['op']=='F'])
