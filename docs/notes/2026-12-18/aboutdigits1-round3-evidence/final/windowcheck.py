import sys,os,json,collections
from pathlib import Path
p=Path(os.environ['PROBE'])/sys.argv[1]
groups=collections.Counter()
tags=(p/'quits').read_text().splitlines()
print(len(tags));assert len(tags)==38
for line in tags:
 tag,pid,ack,code,gone=line.split()
 assert ack=='\'{"ok":1}\\n\'' and code=='0' and gone=='True'
 folder=p/'ui'/tag.replace(':','_')
 name=tag.split(':')[2].split('@')[0]
 for f in sorted(folder.glob('*.json')):
  if f.stem in ['first','last']:continue
  fields={n['path'].split('.')[-1]:n.get('text','') for n in json.loads(f.read_text())['trees'][0]['nodes']}
  status=fields.get('status','');measure=fields.get('measure','')
  if f.stem.isdigit():
   need='Loft 1' if '5760' in measure else 'Hole 1'
   if need not in status or ('5760' in measure and 'Properties measures Loft 1' not in status):print('bad',tag,f.stem,status,measure)
   groups[name,need]+=1
  else:
   groups[name,measure,fields.get('mass_note',''),status,fields.get('selection_note','')]+=1
print(*groups.items(),sep='\n')
