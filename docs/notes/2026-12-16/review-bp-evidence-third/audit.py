import json,os,re
from pathlib import Path
r=Path(os.environ['REVIEW'])
records={p.parent.name:re.search(r'\[makepad-remote\] pid=(\d+)',p.read_text())[1] for p in r.glob('*/app.txt')}
ends={s.split()[0]:s.split()[1] for s in (r/'ends.txt').read_text().splitlines() if s.endswith('quit 0 pgrep absent')}
print('start',len(records),'ends',len(ends),'mismatch',set(records.items())^set(ends.items()))
print('missing remote quit', [p.parent.name for p in r.glob('*/app.txt') if 'remote quit' not in p.read_text()])
print('head/controls',sum('parent-' not in lab and not lab.startswith(('old-','control-','fb-tag','fb-main','main-','hit-tag','hit-main')) for lab in records))
n=0
for back in r.glob('*-back/second.solid'):
 before=back.parent.with_name(back.parent.name[:-5])/'saved.solid'
 if not before.exists() or back.read_bytes()!=before.read_bytes():print('resave diff',back.parent.name)
 else:n+=1
print('regular resaves equal',n)
a=json.loads((r/'readings.json').read_text())
for case in ['legacy','rename','side-double','side-rev','solidpick','entire','collision','mirror','linear','linear-fillet','mirror-fillet','side-count','side-rows']:
 stages=[a[case+'/'+k] for k in ['gone','redo']]+[a[case+'-back/back']]
 valid=[len(set(str(s[i]) for s in stages))==1 for i in (0,3,4)]
 print(case,valid,stages[0][5],stages[1][5],a['parent-'+case+'/redo'][5],stages[0][4][0].split('. How far')[0] if stages[0][4] else '')
for key in ['legacy','rename','collision','entire','side-double','side-rev','solidpick']:
 b=[a['old-'+name+'-'+key+'-back/back'] for name in ['main','tag']]
 print(key,'same returns',b[0]==b[1],'both warn',all('removed_repeats' in a['old-'+name+'-'+key+'/open'][0] for name in ['main','tag']))
for p in sorted(r.glob('*/saved.solid')):
 if p.parent.name.startswith(('key','head-','main-','extra-','fb-','hit-')):continue
 for item in json.loads(p.read_bytes())['items']:
  for name in item.get('pick_names',[]):
   if not name:continue
   seen=set()
   for i,label,kind in name.get('removed_repeats',[]):
    assert i not in seen and [i,label] in name['removed_owners'],p
    seen.add(i)
