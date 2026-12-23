from read import *
old={r['case']:r for r in csv.DictReader((w.parent/'grid2.tsv').open(),delimiter='\t') if r['tree']=='W' and r['kind'] in ('fit','equal')}
with (w/'width.tsv').open('w') as f:
 readp=csv.DictReader((w/'prices.tsv').open(),delimiter='\t')
 out=csv.DictWriter(f,readp.fieldnames,delimiter='\t')
 out.writeheader()
 a=[r for r in readp if r['case'] in old]
 out.writerows(a)
 print('width',len(a),len(set(i['case'] for i in a)),Counter((r['property'],r['change']) for r in a))
 print('all raw',Counter((r['property'],r['change']) for r in csv.DictReader((w/'prices.tsv').open(),delimiter='\t') if r['old_raw']!=r['new_raw'] and r['route']!='failed'))
with (w/'regressions-world.tsv').open('w') as f:
 original=csv.DictReader((w/'head-regressions.tsv').open(),delimiter='\t')
 out=csv.DictWriter(f,original.fieldnames,delimiter='\t')
 out.writeheader()
 for r in original:
  if r['case'].endswith('_single'):
   line=next(l for l in (w/'head-review.out').read_text().splitlines() if 'ROOT ' in l).split('ROOT ')[1]
   import re
   local,world,hand=map(ast.literal_eval,re.findall(r'\[.*?\]',line))
   err=max(abs(x-y) for x,y in zip(world,hand))
   print('local world',local,world,err)
   r.update(c_miss=str(err),c_ok=str(err<=float(r['c_err'])).lower())
  out.writerow(r)
for tag in ('item3','item4','regressions'):
 a=list(csv.DictReader((w/('head-'+tag+'.tsv')).open(),delimiter='\t'))
 b=list(csv.DictReader((Path(os.environ['E'])/'tables'/('trial-'+tag+'.tsv')).open(),delimiter='\t'))
 with (w/('cost-'+tag+'.tsv')).open('w') as f:
  print('case pass figure then now'.replace(' ','\t'),file=f)
  for r,s in zip(a,b):
   assert r['case']==s['case']
   for p in ['v_step','a_step','c_step']:
    if r.get(p,'-') not in ('-', '') and float(r[p])>float(s[p]):
     print(r['case'],r.get('pass','-'),p,s[p],r[p],file=f,sep='\t')
