from table import *
exec(P('../demos2.py').read_text().split('a,b=map')[0].replace('from compare_class import *','').replace('figures.txt','fixtures7.log'))
held={(x['case'],x['op']):ast.literal_eval(x['hand'])for x in read('../held4.tsv')}
baseline=list(read('head/later.tsv'))
fixtures=[l.split('\t') for l in P('head/fixture.tsv').read_text().splitlines()]
later=[];fig=[];demos=[];summaries=[];measured=[];counts=[]
for n in sys.argv[1:]:
 table(n)
 rows=list(read(n+'/measured.tsv'));
 for x in rows:x.setdefault('axes','')
 assert len(rows)==11916
 if n=='head':head=rows
 for g in ['single','chain','class','line']:
  for route in ['new','command','mesh']:
   z=[(x,y) for x,y in zip(head,rows)if y['group']==g and y['route']==route]
   summary=dict(option=n,group=g,route=route,cells=len(z),raw_changes=sum(any(abs(float(x[k])-float(y[k]))>1e-9 for k in ['raw','avol'])for x,y in z),written_changes=sum(any(x[k]!=y[k]for k in ['vshown','ashown','cshown'])for x,y in z))
   for q in 'vac':
    for f in ['estimate','half','step']:
     k=q+f+'_out';summary[k]=sum(int(y[k])for x,y in z)
   summaries.append(summary)
 for x,y in zip(head,rows):
  assert list(x.values())[:7]==list(y.values())[:7]
  measured.append(dict(option=n,**y,raw_same=all(abs(float(x[k])-float(y[k]))<=1e-9 for k in ['raw','avol']),written_changed=any(x[k]!=y[k]for k in ['vshown','ashown','cshown'])))
 m=list(read(n+'/later.tsv'));assert len(m)==len(baseline)==577
 for x,y in zip(baseline,m):
  k=x['case'],x['op'];assert k==(y['case'],y['op'])
  actual=(int(y['faces']),int(y['edges']))if y['state']=='built' else None
  if k in held:counts.append(dict(option=n,case=k[0],op=k[1],hand=held[k],actual=actual,changed=actual!=held[k]))
  changes=' '.join(c for c in ['state','why','stored','described','resolved','stock_faces','stock_edges','faces','edges']if x[c]!=y[c])
  later.append(dict(option=n,**y,changed=changes,figure_change=x['text']!=y['text']))
 samples=[l.split('\t')for l in P(n+'/fixture.tsv').read_text().splitlines()]
 assert len(samples)==len(fixtures)==17
 for x,y in zip(fixtures,samples):
  assert x[0]==y[0]
  fig.append(dict(option=n,**dict(zip('name V A C rawV rawA rawC errV errA errC'.split(),y)),changed=x[1:4]!=y[1:4]))
 for row in probe(n):demos.append(dict(option=n,**dict(zip('demo check target value holds'.split(),row))))
 print(n,'held',sum(x['option']==n for x in counts),'changed',sum(x['option']==n and x['changed']for x in counts),'later',Counter(x['changed'] for x in later if x['option']==n),'figure changes',sum(x['figure_change']for x in later if x['option']==n),'fixtures',[(x['name'],x['V'],x['A'],x['C'])for x in fig if x['option']==n and x['changed']],'demo failures',[x for x in demos if x['option']==n and not x['holds']])
 print('bytes changed',sum((P('head/saved')/p.name).read_bytes()!=p.read_bytes()for p in P(n+'/saved').iterdir()))
for name,rows in [('summary',summaries),('measures',measured),('counts',counts),('later',later),('fixtures',fig),('demos',demos)]:write('../round3_'+name+'.tsv',rows)
