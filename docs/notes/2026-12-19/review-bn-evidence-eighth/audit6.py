from review import *
import collections,csv
def audit():
 qs=(D/'quits').read_text().splitlines()
 pids=set();wins=set()
 for row in qs:
  tag,pid,code,confirmed,ans=row.split(' ',4)
  assert tag not in wins
  wins.add(tag);pids.add(pid)
  wr=D/'windows'/tag
  assert '[makepad-remote] pid='+pid in (wr/'app.out').read_text()
  assert code=='0' and confirmed=='True' and '"ok":1' in ans,row
 print(len(wins),'quit; distinct pids',len(pids))
 print('not confirmed',set(p.name for p in (D/'windows').iterdir())-wins)
 r=sp.run(['/usr/bin/pgrep','-x','solid'],capture_output=True,text=True)
 assert r.returncode in (0,1)
 print('remaining pids',pids & set(r.stdout.split()))
 for command in ['mainSolid','fourthSolid']:
  r=sp.run(['/usr/bin/pgrep','-x',command],capture_output=True,text=True)
  print(command,'remaining',pids & set(r.stdout.split()))
 print(collections.Counter(n.split('-')[0] for n in wins))
 bad=[];missing=[];counts=collections.Counter()
 with (D/'observations.tsv').open('w') as rec:
  out=csv.writer(rec,delimiter='\t');out.writerow(['window','step','bar','picks','focus','Value','selection','Size','Size selection','Value selection','saved numbers'])
  for name in sorted(wins):
   folder=D/'windows'/name
   if not (folder/'saved.json').exists():missing.append(name)
   for v in map(json.loads,(folder/'states').read_text().splitlines()):
    key=v['step'];file=folder/(key+'.json');numbers=None
    if file.exists() and 'Saved' in v['bar'] or key.endswith('-after') and 'Saved' in v['bar']:
     if not file.exists():file=folder/(key[:-6]+'.json')
     if file.exists():
      numbers=[x['value'] for i in json.loads(file.read_text())['items'] if 'sketch' in i for x in i['sketch']['constraints'] if 'value' in x]
    out.writerow([name]+[v.get(k) for k in ['step','bar','pick','focus','value','sel','size','sizeSel','valueSel']]+[numbers])
    counts['fields']+=1
   if (folder/'saved.json').exists() and not any('Saved' in q['bar'] for q in map(json.loads,(folder/'states').read_text().splitlines())):bad.append((name,v['bar'][:38]))
   counts['saves']+=len(list(folder.glob('*.json')))
 print(counts,'no final save',missing,'verify',bad)
if __name__=='__main__':audit()
