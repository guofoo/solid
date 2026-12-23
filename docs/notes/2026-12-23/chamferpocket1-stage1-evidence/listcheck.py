import re,os,csv,pathlib,itertools
D=pathlib.Path(os.environ['D'])
def variants(path,enum):
 s=pathlib.Path(path).read_text().split('pub enum '+enum+' {',1)[1].split('\n}',1)[0]
 return re.findall('^    ([A-Z][a-zA-Z]*)',s,re.M)
def rows(n):
 return list(csv.DictReader(open(D/n),delimiter='\t'))
kinds=variants('crates/model/src/document.rs','Kind')
holes=variants('crates/model/src/hole.rs','HoleKind')
modes=variants('crates/model/src/document.rs','CombineMode')
finish=[k.lower() for k in kinds if k in ('Fillet','Chamfer')]
routes={'Combine.Cut':['pocket','slot'],'Combine.Union':['join'],'Combine.Intersect':[], 'Shell':['shell'],'Rib':['rib'],'Hole':holes+['axial']}
neutral={'Imported','Shape','Sketch','Plane','Extrude','Sweep','Loft','Revolve','Pattern','Mirror'}
assert set(kinds)==neutral|{'Fillet','Chamfer','Hole','Shell','Rib','Combine'}
assert set(modes)=={'Union','Cut','Intersect'}
case={c:k for k,cs in routes.items() for c in cs}
keys=[(c,f,g) for c,f,g in itertools.product(case,finish,[0.,.001,.1,1.])]
def name(c,f,g):return f'{c}-{f}-{g:.5f}-final'
allrows={}
for tree in ('base','K','V'):
 a=rows(tree+'/class-audit.tsv')
 allrows[tree]={r['key']:r for r in a}
 assert len(a)==len(keys) and set(allrows[tree])=={name(*k) for k in keys}
with open(D/'class-by-feature.tsv','w') as out:
 w=csv.writer(out,delimiter='\t',lineterminator='\n')
 w.writerow(['Kind','case','finish','g','base','K','V'])
 for c,f,g in keys:
  w.writerow([case[c],c,f,g]+[r['result']+' '+r['route'] for r in (allrows[t][name(c,f,g)] for t in allrows)])
print(len(keys),'cases x 3 trees; all present')
