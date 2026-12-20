from pathlib import Path
import collections,os,csv,math
D=Path(os.environ['D'])
def rows(key):return list(csv.DictReader(open(D/(key+'.tsv')),delimiter='\t'))
for key in ('law2_open','law2_keep','law2_travel','law2_else','law2_file'):
 a=rows(key)
 print(key,len(a),collections.Counter((r.get('source',''),r['result']) for r in a))
 if key=='law2_open':
  print('tracked',len(set(r['case'].split(' #')[0] for r in a if r['pick']=='tracked')),sum(r['pick']=='tracked' for r in a))
  print('cases',collections.Counter(r['case'].split('-')[4] for r in a if r['result']!='same'))
  print('unique inputs with changes',len({(D/'baseline'/(r['case']+'.solid.unchecked')).read_bytes() for r in a if r['result']!='same'}))
 if key=='law2_keep':
  for q in ['legacy','new']:
   for c in ['made','toggle','back']:
    b=[r for r in a if r['source']==q and r['case'].endswith(c)]
    assert len(b)==324
    if c=='toggle':assert all(r['reopened']=='same' for r in b)
    print(q,c,collections.Counter(r['result'] for r in b))
  print('legacy agreement',collections.Counter(r['comparison'] for r in a if r['source']=='legacy'))
  print('silent',[(r['case'],r['law_centroid']) for r in a if r['source']=='new' if r['result']=='silent' and r['case'].endswith('toggle')])
 if key=='law2_else':
  print('all history',sum(int(r['old_volume']) for r in a if r['source']=='corpus'))
  assert all(r['result']=='same' for r in a)
 if key=='law2_file':
  assert all(r['result'] in ['same','explicit empty','refused'] for r in a)
  print('all v46',collections.Counter(r['main_response'] for r in a if r['result']=='refused'))
 if key=='law2_travel':
  print('changes',[r['case'] for r in a if r['source']=='legacy' and r['result']!='same'])
  print('comparison',collections.Counter((r['control'],r['result']) for r in a if r['source']=='new'))
  assert all(r['control']=='pass' for r in a if r['source']=='new' and r['result']=='right' and not r['case'].endswith('made'))
print('off pick',collections.Counter(('marked' if 'instance 1' in r['pick'] else 'unmarked') for r in rows('baseline-mirror') if r['made_keep']=='false' and r['change']=='made'))

import json
assert all(len(list((D/s).glob('*.solid.unchecked')))==1608 for s in ['new','legacy','opened'])
assert all(r['comparison']=='same' for r in rows('law2_keep') if r['source']=='legacy')
assert all(r['result']=='same' for r in rows('law2_travel') if r['source']=='legacy')
assert all(r['result']=='same' for r in rows('law2_open'))
assert all(r['result'] in ['right','failed'] for r in rows('law2_keep')+rows('law2_travel') if r['source']=='new')
for mode in ['opened','legacy','new']:
 for err in D.glob(mode+'-*.stderr'):
  assert 'UNREADABLE' not in err.read_text() and 'ROUNDTRIP' not in err.read_text()
print('round trips clean')
for r in rows('law2_file'):
 if r['source']=='new':
  d=json.loads((D/'new'/r['case']).read_bytes())
  for item in d['items']:
   for pick in item.get('pick_names',[]):
    if pick and ('fixed_to' in pick):assert pick['fixed_to']
 else:assert r['result']=='same'
print('radial',collections.Counter((r['source'],r['result']) for r in rows('radial_toggles')))
