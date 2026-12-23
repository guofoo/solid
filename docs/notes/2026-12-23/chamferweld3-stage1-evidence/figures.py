import csv,os,math,collections
from pathlib import Path
d=Path(__file__).parent
def read(filename):return list(csv.DictReader((d/filename).open(),delimiter='\t'))
full=read('fulllaw-law.tsv')
for a in [full[:102],full[:90],full[90:102]]:
 q=max(a,key=lambda x:abs(float(x['pred'])-float(x['miss'])))
 print(len(a),q['id'],abs(float(q['pred'])-float(q['miss'])))
for tag in ['full','K','B','C']:
 if not (d/(tag+'law-law.tsv')).exists():continue
 table=read(tag+'law-law.tsv')
 print(tag,'sweep',collections.Counter((x['route'],x['ok']) for x in table[:102]))
 for x in table:
  if x['id'].startswith('R0_L30_g45_Z_2_'):print(x['id'],x['shown'],x['step'],x['miss'],x['doubt'])
for x in full:
 if x['id'].startswith(('cross_','hole_')):print(x['id'],float(x['v'])-float(x['vhand']),x['dv'])
