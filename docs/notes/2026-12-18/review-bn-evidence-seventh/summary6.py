from results5 import *
import csv
def times():
 for f in sorted(D.glob('*.times')):
  rows=f.read_text().splitlines()
  if len(rows)<2:print(f.stem,'running');continue
  o=f.with_suffix('.out').read_text()
  print(f.stem,int(rows[1].split()[0])-int(rows[0].split()[0]),rows[1].split()[2:],re.findall('^test result: (?:ok|FAILED)\\. (\\d+) passed; (\\d+) failed; (\\d+) ignored',o,re.M),re.findall(r'^(?:error|Traceback|AssertionError|Exception:|demos:).*',o,re.M)[:3])
def summary():
 ns=[i.split()[0] for i in (D/'quits').read_text().splitlines()]
 print(len(ns),collections.Counter(n.split('-')[0]for n in ns))
 print(collections.Counter('main' if n.startswith(('base-','plain-','bindbase-')) else '28549000' if n.startswith(('old-','prior-','bindold-')) else 'e3686d76' for n in ns))
 for n in ns:
  if not (D/'windows'/n/'saved.json').exists():print(n,'no file')
 for prefix in ['base','old']:
  compare('six',prefix,'draw-*')
  compare('six',prefix,'ordinary-*')
  compare('current',prefix,'ordinary-*')
 for n,p in windows('*-ordinary-*'):
  if (p/'saved.json').exists():
   doc=sk(p)
   print(n,len(doc['curves']),disk(p),[point for point in doc['points'] if point['id'] in (58,2)])
def shots(globs):
 for g in globs:
  for n,p in windows(g):
   if not (p/'saved.json').exists():continue
   a=states(p); v=next((a[k] for k in ['finished','answer','after']if k in a),{})
   sol=a.get('solve2',a.get('second',{}))
   print(n,sol.get('value',''),sol.get('bar','')[:12],v.get('value'),v.get('size'),v.get('bar','')[:14],disk(p), [(i['id'],i['name']) for i in file(p)['items'] if 'Wanted' in i['name']])
if __name__=='__main__':
 if sys.argv[1]=='summary':summary()
 elif sys.argv[1]=='times':times()
 else:shots(sys.argv[1:])
