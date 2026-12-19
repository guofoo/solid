import json,os,sys,re,csv
from pathlib import Path
r=Path(os.environ['R'])
tag=sys.argv[1]
home=r/('ui-'+tag)
home.mkdir()
os.environ['REVIEW']=str(home)
from probe import win,data
rows={}
for line in (r/(tag.split('_')[0]+'-measure.out')).read_text().splitlines():
 if not line.startswith("READ\t"):continue
 _,case,stage,stored,raw=line.split('\t')
 content=json.loads(raw)
 if content:
  d=json.loads(content)
  file=d['items'][-1]['pick_names'][0]['description']
  (home/(case+'-'+stage+'.solid')).write_text(content)
 else:file='—'
 rows[case,stage]=(stored,file)
assert len(rows)==30,len(rows)
def fields(w,step):
 w.stable()
 w.show(step,grab=step in ['removed','reopen'])
 get=lambda key:next((n['name'] or n['value'] for n in w.n if n['path'].endswith('.'+key)),'')
 return get('size_heading'),get('status'),get('build_state')
with (home/'read.tsv').open('w') as f:
 t=csv.writer(f,delimiter='\t',lineterminator='\n')
 t.writerow(['build','case','step','stored','disk','heading','bar','detail'])
 for case in ['top','bottom','linear','plain','plane']:
  name='Plane 1' if case=='plane' else 'Sketch 1'
  def record(w,step):
   w.focus(name,'focus-'+step)
   if case!='plain' and step not in ('pick','save'):
    w.wait('final failure of '+name,lambda:any(b.startswith(name+' (failed)') for b in w.names) and any('is gone.' in a for a in w.txt))
    w.focus(name,'failed-'+step)
    w.wait("selected failure detail",lambda:all(any(n['path'].endswith('.'+field) and 'is gone.' in n['name'] for n in w.n) for field in ['status','build_state']))
   result=fields(w,step)
   print('RESULT',case,step,rows[case,step],result,flush=True)
   t.writerow([tag,case,step,*rows[case,step],*result]);f.flush()
  with win(home/(case+'-save.solid'),case) as w:
   record(w,'pick')
   w.write('first')
   record(w,'save')
   if case!='plain':
    w.press('Linear Pattern 1' if case=='linear' else 'Mirror 1','Remove Feature')
    w.wait('failed support',lambda: any(b.startswith(name+' (failed)') for b in w.names))
   record(w,'removed')
   path=w.write('second')
   assert data(path)['items'][-1]['pick_names'][0]['description']==rows[case,'resave'][1]
   record(w,'resave')
   old=home/(case+'-older.solid')
   old.write_text(re.sub(r',"removed_repeats":\[\[.*?\]\]','',path.read_text()))
   assert 'removed_repeats' not in old.read_text()
   record(w,'strip')
  with win(old,case+'-back') as w:
   record(w,'reopen')
   again=w.write('again')
   assert again.read_bytes()==old.read_bytes()
