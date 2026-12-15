from routes import *
import csv
for r in csv.DictReader((report/'A.tsv').open(),delimiter='\t'):
 if r['action']!='open' or not r['omitted']:continue
 doc=r['doc'];marks=json.loads((windows/('A-'+doc)/'marks.json').read_text())
 for name in r['omitted'].split(', '):
  j=[n.split(' (')[0] for n in marks].index(name)
  wd=r['width']
  with window(f'open-{doc}-{wd}-{j}',parts/(doc+'.solid')) as w:
   size(w,int(wd));ready(w)
   t=record(w,'open',t=done(w))
   w.press(marks[j]);record(w,'pick',t=done(w))
with window('stable0',parts/'plainmixed.solid') as w:
 size(w,760);ready(w);edit(w);w.press('Line');w.click(289,340);w.click(341,324);w.click(421,265)
 w.press('Save');record(w,'saveline',True,w.wait('Saved '))
