from pathlib import Path
import re
D=Path(__file__).parent
for f,out in [('tables','tables'),('verify2','verify')]:
 s=(D.parent/(f+'.py')).read_text()
 s=re.sub('law_(open|keep|travel|else|file)',r'law2_\1',s).replace("D/'readers.txt'","D/'readers3.txt'")
 if f=='tables':
  s=s.replace("recheck,y['verdict']","recheck,delta(x,y),y['verdict']").replace('law_reason reopened result','law_reason reopened comparison result')
  s=s.replace(' if not copies:\n  eq=', ' if True:\n  eq=')
  s=s.replace("write('radial_toggles'", """for file in sorted((D/'opened').iterdir()):
 data=file.read_bytes();doc=json.loads(data)
 eq=data==(D/'baseline'/file.name).read_bytes()
 files.append(['opened',file.name,doc['version'],'[]' if b'fixed_to' not in data else 'marked',eq,'','same' if eq and b'fixed_to' not in data else 'different'])
write('radial_toggles'""")
 else:
  s=s.replace("print('silent',", "print('legacy agreement',collections.Counter(r['comparison'] for r in a if r['source']=='legacy'))\n  print('silent',")
  s=s.replace("[(r['case'],r['law_centroid']) for r in a", "[(r['case'],r['law_centroid']) for r in a if r['source']=='new'")
  s+="""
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
"""
 (D/(out+'.py')).write_text(s)
