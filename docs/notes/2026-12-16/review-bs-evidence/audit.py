from pathlib import Path
from collections import Counter
import json,re,subprocess
r=Path(__file__).resolve().parent
alltext=(r/'windows.log').read_text().splitlines()
starts=[(m[1],m[2]) for x in alltext if (m:=re.fullmatch(r'START (.*) pid (\d+) width .*',x))]
quits=[(m[1],m[2]) for x in alltext if (m:=re.fullmatch(r'QUIT (.*) pid (\d+) exit 0 gone True',x))]
print('starts, quits, paths',len(starts),len(quits),len(list((r/'w').iterdir())))
print('unmatched',Counter(starts)-Counter(quits),Counter(quits)-Counter(starts))
for name,pid in starts:
 p=r/'w'/name
 txt=(p/'app.log').read_text(errors='replace')
 if f'[makepad-remote] pid={pid} ' not in txt or 'remote quit' not in txt: print('audit',name,pid)
print('direct quit commands confirmed in own app logs',sum('remote quit' in (p/'app.log').read_text(errors='replace') for p in (r/'w').iterdir()))
print('versions',Counter(line.split(' bin ')[1] for line in alltext if line.startswith('START ')))
for n in ['replays','side','measured','stair','guide','rimedge','operand','disk','stairdisk']:
 s=(r/(n+'.txt')).read_text()
 print(n,s.count('START '),s.count('gone True'),s.count('Traceback'),s.count('same bytes True'),s.count('volume 3600 mm3'),s.count("'value': 75.0"))
s=Path('docs/notes/2026-12-06/by-hand-12/parts/stair.solid').read_bytes()
print('stair',len(s),sum(p.read_bytes()==s for p in (r/'w').glob('bs-*/part.solid')),sum(p.read_bytes()==s for p in (r/'w').glob('stairdisk-*/part.solid')))
for p in sorted((r/'w').glob('*/part.solid')):
 if not any(p.parent.name.startswith(n) for n in ('retry-','main-','outpoint','onpoint','early-','near-','pair-')):continue
 d=json.loads(p.read_text())
 sketch=next(i for i in d['items'] if i['name']=='Sketch 3')['sketch']
 print(p.parent.name,sketch['points'][1]['at'][0],sketch['part_curves'],sketch['constraints'][-1].get('value'))
