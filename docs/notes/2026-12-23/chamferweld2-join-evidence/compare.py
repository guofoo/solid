import os,csv
from pathlib import Path
w=Path(os.environ['W']);e=Path(os.environ['N'])/'review-dw-second-read-evidence/tables'
def records(p):
 return list(csv.DictReader(p.open(),delimiter='\t'))
def rows(p):
 return {round(float(r['size'])-2,8):r for r in records(p) if r['case'].startswith('curved_inside_fitted_trim_')}
old=rows(w.parent/'r4/head-item3.tsv')
before=records(w/'before.tsv')
base=rows(e/'r2-base-item3.tsv');trial=rows(e/'r2-trial-item3.tsv')
stock=7080.7940731647
with (w/'law-r.tsv').open('w') as f:
 print('gap old_exact_volume previous_removed allowance slack excess_after_slack base_route trial_route measured_route'.replace(' ','\t'),file=f)
 for g in sorted(old):
  v=float(old[g]['v_raw'])
  delta=stock-v
  allowance=15*(2+g)**2
  excess=delta-allowance-stock*1e-9
  b=base[g];tr=trial[g];meas=next(t for t in before if float(t['gap'])==g and t['pass']=='built' and t['field']=='V')
  assert b['route']==tr['route']==('about' if excess>0 else 'exact')
  assert meas['route']==('triangles' if excess>0 else 'exact')
  assert abs(float(meas['raw'])-float(tr['v_raw'])) <1e-9
  print(g,v,delta,allowance,stock*1e-9,excess,b['route'],tr['route'],meas['route'],sep='\t',file=f)
