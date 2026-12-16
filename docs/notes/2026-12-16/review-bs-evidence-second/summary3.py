from driver import *
from collections import Counter
txt=LOG.read_text().splitlines()
starts=[(m[1],m[2]) for x in txt if (m:=re.fullmatch(r'START (.*) pid (\d+) width .*',x))]
quits=[(m[1],m[2]) for x in txt if (m:=re.fullmatch(r'QUIT (.*) pid (\d+) exit 0 gone True',x))]
print('start, end, folders',len(starts),len(quits),len(list((R/'w').iterdir())))
print('unmatched',Counter(starts)-Counter(quits),Counter(quits)-Counter(starts))
print('builds',Counter(x.split(' bin ')[1] for x in txt if x.startswith('START ')))
print('app quit markers',sum('remote quit' in (R/'w'/name/'app.log').read_text(errors='replace') for name,pid in starts))
print('app pid markers',sum(f'[makepad-remote] pid={pid} ' in (R/'w'/name/'app.log').read_text(errors='replace') for name,pid in starts))
readings={}
for name,pid in starts:
 p=R/'w'/name
 for j in p.glob('*.json'):
    nodes=json.loads(j.read_bytes())
    b=' | '.join(n.get('name') or n.get('text') or n.get('value') or '' for n in nodes if n['role']=='static_text' and (n.get('path','').endswith('.status') or n.get('path','').endswith('sketch_status')))
    readings[name+'/'+j.stem]={'bar':b,'inside':any(n.get('name')=='Finish Sketch' for n in nodes),'fields':[n.get('value') for n in nodes if n['role']=='text_field']}
(R/'readings.json').write_text(json.dumps(readings,ensure_ascii=False,indent=2))
print('snapshots',len(readings))
for label in ['stair-','step0','bs-']:
 print(label,'byte identical',sum(p.read_bytes()==STAIR.read_bytes() for p in (R/'w').glob(label+'*/part.solid')))
for p in sorted(R.glob('*.txt')):
 t=p.read_text()
 if 'START ' not in t:continue
 print(p.name,'windows',t.count('START '),'errors',t.count('Traceback'),'volume',t.count('volume 3600 mm3'),'diam',t.count("'value': 75.0"))
