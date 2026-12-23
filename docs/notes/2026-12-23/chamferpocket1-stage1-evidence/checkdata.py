import pathlib,os,csv,ast,collections
D=pathlib.Path(os.environ['D'])
def table(p):return list(csv.DictReader(open(D/p),delimiter='\t'))
a,b=[ast.literal_eval(l.split(': ',1)[1]) for l in open(D/'V-model.log') if l.strip().startswith(('left: ["torus','right: ["torus'))]
print('V chamferend actual only',set(a)-set(b),'expected only',set(b)-set(a))
for tag in ['base','K','V','control-tables']:
 out=csv.writer(open(D/tag/'pocket-full.tsv','w'),delimiter='\t',lineterminator='\n')
 src=table(tag+'/pocket.tsv');checks=table(tag+'/pocket-audit.tsv')
 out.writerow([*src[0]]+list(checks[0])[2:14]+['uniqueFacetsEdges','independentSignedVolume'])
 for r,c in zip(src,checks):
  assert r['key']==c['key']
  vol=0.;edges=set()
  if r['route']!='refused':
   for line in open(D/tag/(r['key']+'.facets')):
    xs=list(map(float,line.split()[1:]))
    t=[tuple(xs[i:i+3]) for i in (0,3,6)]
    for p,q in zip(t,t[1:]+t[:1]):edges.add(tuple(sorted(tuple(round(x,8) for x in pt) for pt in [p,q])))
    a,b,e=t
    vol+=sum(a[i]*(b[(i+1)%3]*e[(i+2)%3]-e[(i+1)%3]*b[(i+2)%3]) for i in range(3))/6
   assert abs(vol-float(r['rawV']))<1e-7,(tag,r['key'],vol,r['rawV'])
  out.writerow([*r.values()]+list(c.values())[2:14]+([len(edges),vol] if edges else ['-','-']))
 for name in ['class','pocket','below']:
  rows=table(tag+'/'+name+'.tsv');assert len(rows)==len(table(tag+'/'+name+'-audit.tsv'))
  print(tag,name,len(rows),collections.Counter((r['result'],r['route']) for r in table(tag+'/'+name+'-audit.tsv')))
