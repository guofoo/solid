from extra import *
def check(k):
 d=data(E/'legacy/saved.solid')
 n=d['items'][-1]['pick_names'][0]
 records=n['removed_repeats']
 row=records[0]
 if k=='unknown':row[2]='spiral'
 if k=='name':row[1]='East'
 if k=='id':row[0]=2
 if k=='noowner':del n['removed_owners']
 if k=='dupe':records.append(row.copy())
 if k=='short':row.pop()
 if k=='long':row.append(0)
 if k=='empty':records.clear()
 if k=='wrong':row[2]='mirror'
 if k=='unrelated':
  n['removed_owners'].append([2,'unrelated']);records.append([2,'unrelated','mirror'])
 if k=='string':n['removed_repeats']='none'
 if k=='badtext':n['description']='copy 202, stale text'
 if k=='absent':del n['removed_repeats']
 lab='key-'+k
 src=make(lab,d)
 with launch(src,lab) as q:
  w=W.__new__(W);w.rc,w.home,w.path=q;w.label=lab
  w.wait('file accepted or refused',lambda:any('Could not open' in n or 'Opened part.solid' in n or 'invalid named picks' in n for n in w.txt))
  w.stable();w.show('result')
  print('RESULT',k,[n for n in w.txt if any(x in n for x in ('invalid','Could not open','Opened part.solid'))])
  if any(x.startswith('Chamfer 1') for x in w.names):
   w.focus('Chamfer 1','words');z=w.write('saved');print('WROTE',k,data(z)['items'][-1]['pick_names'][0].get('removed_repeats'))
  else:assert w.path.read_bytes()==src.read_bytes()
for case in sys.argv[1:]:
 try:check(case)
 except Exception:traceback.print_exc()
