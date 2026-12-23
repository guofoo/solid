from read import *
e=Path(os.environ['E'])/'tables'
def rows(p):
 with p.open() as f:return list(csv.DictReader(f,delimiter='\t'))
for name in ['item3','item4','regressions']:
 a=rows(w/('head-'+name+'.tsv'))
 b=rows(e/('trial-'+name+'.tsv'))
 print(name,len(a),Counter(r['route'] for r in a),Counter((r['v_ok'],r['a_ok'],r['c_ok']) for r in a))
 for col in ['route','v_raw','a_raw']:
  print(col,sum(r[col]!=q[col] for r,q in zip(a,b)))
 print('misses',[r['case'] for r in a if 'false' in [r['v_ok'],r['a_ok'],r['c_ok']]][:20])
if (w/'head-item6-tracked.tsv').exists():
 a=rows(w/'head-item6-tracked.tsv')
 b=rows(w/'main-item6-tracked.tsv')
 print('roots',len(a),len(b),Counter(r['route'] for r in a))
 print('changes',[(r['part_and_root'],[k for k in r if r[k]!=q[k]]) for r,q in zip(a,b) if r!=q][:10])
