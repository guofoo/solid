from finalstats import *
runs=(report/'closed.txt').read_text().splitlines()
pids=set()
for line in runs:
 name,pid,code,*rest=line.split()
 d=windows/name
 assert code=='0' and 'absent from pgrep' in line
 assert f'pid={pid} ' in (d/'app.log').read_text()
 assert "('quit',)" in (d/'trace.txt').read_text()
 assert 'remote quit' in (d/'app.log').read_text()
 pids.add(pid)
assert len(list(windows.glob('*/app.log')))==len(runs)
p=sp.run(['/usr/bin/pgrep','-x','solid'],capture_output=True,text=True)
assert p.returncode in (0,1) and not pids.intersection(p.stdout.split())
print('windows',len(runs),'pids',len(pids),'all quit, status 0, absent from pgrep')
print('images',len(list(windows.glob('*/*.png'))))
print('date',sp.check_output(['/bin/date'],text=True).strip())
print('branch',sp.check_output(['git','branch','--show-current'],text=True).strip())
print('HEAD',sp.check_output(['git','rev-parse','HEAD'],text=True).strip())
print('status',repr(sp.check_output(['git','status','--short'],text=True)))
aa=tab('A')
for v in [1,2,3,5]:
 subset=[a for a in aa if len(json.loads((windows/('A-'+a['doc'])/'marks.json').read_text()))==v]
 print('A rows',v,len(subset),Counter(a['kind'] for a in subset))
print('holding same marked',Counter((r['selection'],r['kind']) for r in aa if r['kind'] in ('all','some')))
allb=tab('B')+tab('B-hand')+[r for r in tab('B-extra') if r['action']!='finish']
print('B',len(allb),Counter(r['outcome'] for r in allb))
print('can show',Counter((r['free'],r['possible'].endswith('…')) for r in allb if r['outcome']=='lost'))
print('exit counts',Counter((r['action'],r['outcome']) for r in allb))
print('lines',Counter((r['outcome'],r['readout_line']) for r in allb))
print('B hand',Counter((r['window'].split('-')[1],r['constraint']) for r in tab('B-hand') if r['action']=='first'))
print('event',Counter((r['width'],r['used'],r['possible_line']) for r in tab('B-extra') if r['action']=='after'))
print('C',Counter(r['three'] for r in tab('C')),Counter(r['twice'] for r in tab('C')))
print('C non-Save',Counter((r['lines'],r['three']) for r in [r for r in tab('C') if not r['text'].startswith('Saved ')][:20]))
print('C 760 hint difference',[(r['label'],r['nav'],r['actual_hint']) for r in tab('C') if r['nav']!=r['actual_hint']])
print('C top20 1/3 count',Counter((r['marks'],r['model']) for r in tab('C-replay') if r['label'] in {a['label'] for a in tab('C')[:20]}))
print('first three stack',[(d.name,status(textat(d,'created'))[-65:]) for d in windows.glob('C-stack*')])
with Metric() as m:
 for k in [6,12,50]:
  compact=f'Count {k}. Linear Pattern 1: 2 of {k} holes cut. Copies 3–{k} land off the part and remove nothing. Check the pattern’s spacing, count or plane'
  print(k,compact,[m.shape(compact,w)[1] for w in (760,1000,1320)])
 print('B late full row room',m.shape(status(textat(windows/'B-latefull-1000','row')),1000),m.shape('Sketch…',1000))
