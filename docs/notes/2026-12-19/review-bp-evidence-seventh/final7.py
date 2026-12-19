from audit import *
def extract(t,field):
 return {line.split(' ',2)[1]:line.split(' ',2)[2] for line in (E/('bodies-'+t+'.out')).read_text().splitlines() if line.startswith(field+' ')}
def minuswords(word):return re.sub(r'Some\(\("(?:\\.|[^"\\])*", ','Some((',word)
a,b=[extract(t,'VOLUME') for t in ['main','trial']]
print('volumes',len(a),len(b),'differences',sum(a[p]!=b.get(p) for p in a),'refusals',sum('REFUSED' in t for t in list(a.values())+list(b.values())))
for p in a:
 if a[p]!=b.get(p):print('VOL',p,a[p],b.get(p))
c,d=[extract(t,'PICKS') for t in ['main','trial']]
print('picks',len(c),len(d),'shown differences',sum(c[k]!=d.get(k) for k in c),'structure or stored differences',sum(minuswords(c[k])!=minuswords(d[k]) for k in c))
groups=Counter();badfiles=[]
for p in sorted(E.glob('*-head*/*.solid')):
 k=p.parent.name
 if k.startswith('returned-') or p.name=='part.solid' or '-head' not in k:continue
 q=E/k.replace('-head','-main')/p.name
 if not q.exists():print('MISSING',p);continue
 group='extra' if k.startswith(('edge-','cap-')) else 'regular'
 groups[group]+=1
 groups[(group,'byte')]+=p.read_bytes()==q.read_bytes()
 groups[(group,'strip')]+=norm(p)==norm(q)
 groups[(group,'desc')]+=desc(p)==desc(q)
 groups[(group,'body')]+=a[str(p)]==b[str(q)]
 if a[str(p)]!=b[str(q)]:print('BODY',k,p.name)
 if norm(p)!=norm(q):
  print('DIFF',k,p.name)
  def without(p):
   v=data(p)
   for i in v['items']:
    for n in i.get('pick_names',[]):
     if n:
      for key in ['removed_owners','removed_repeats','description']:n.pop(key,None)
   return v
  assert without(p)==without(q)
print(groups)
for p in sorted((E/'parts').glob('*-head-*.solid')):
 q=p.parent/p.name.replace('-head-','-main-')
 print('TEST',p.name,p.read_bytes()==q.read_bytes(),norm(p)==norm(q))
for sub,rev in [('trial','23ee25c1'),('control','ff2fa610')]:
 root=E/sub
 paths=['crates/model/src/document.rs','crates/model/src/document/finish_edges.rs','crates/model/tests/removealone1.rs']
 for k in paths:assert (root/k).read_bytes()==sp.check_output(['git','-C',os.environ['BASE'],'show',rev+':'+k])
 print('extra test files',list((root/'crates/model/tests').glob('bp_*.rs')))
for k in ['cause-head/before.solid','cause-head/failed.solid','repeat-low-head/failed.solid','input-twice-head/input.solid','input-twice-head/removed.solid']:
 print('RESULT',k,a[str(E/k)].strip())
