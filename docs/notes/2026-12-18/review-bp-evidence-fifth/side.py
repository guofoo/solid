from extra import *
def side(case,control):
 lab=('parent-' if control else '')+'side-'+case
 row='Linear Pattern 1';mir='Mirror 1';ch='Chamfer 1'
 source=Path(os.environ["PREV"])/'rename/before.solid'
 if case=='double':source=Path(os.environ["PREV"])/'inner/before.solid'
 if case=='rev':source=Path(os.environ["PREV"])/'reverse-ready/saved.solid'
 if case=='keep':source=Path(os.environ["PREV"])/'mirror/before.solid';row=mir
 if case=='rows':
  d=data(Path(os.environ["PREV"])/'legacy/before.solid')
  d['items'][-2]['pattern'].update(second_spacing=12.,second_count=3)
  source=make(lab+'-input',json.loads(json.dumps(d).replace('instance 201','instance 401')))
 with win(source,lab,control) as w:
  if case=='rev':
   w.view('Top',math.sqrt(5600));w.hit(8,-12);w.show('pick');assert 'Selected edge' in w.all;w.press('Chamfer')
  w.focus(ch,'start'); w.write('before')
  if case in ['double','rev']:
   first,last=(mir,row) if case=='double' else (row,mir)
   w.focus(last,'inside');w.press('Remove Feature');w.stable();w.show('refusal')
   w.focus(first,'outside');w.press('Remove Feature');w.stable();w.show('first');w.focus(ch,'afterone');w.write('one')
   w.press('Undo');w.focus(ch,'restored');w.press('Redo');w.focus(ch,'redone')
   w.focus(last,'panel');getfield(w,'name','Locating lugs')
   w.focus(ch,'renamed');w.write('two');row='Locating lugs'
  if case=='source':w.focus('Hole 1','source');getfield(w,'name','Ports')
  if case=='part':w.focus('Part 1','part');getfield(w,'name','Lid')
  w.focus(row,'remove')
  if case in ['odd','marker','tricky','long']:
   v=dict(odd='Rail: "stop" A',marker='Rails (owner removed) East',tricky='copy 3',long='Rail across the entire length of the mounting channel '+'A'*70)[case]
   getfield(w,'name','Renamed once');w.focus('Renamed once','once');getfield(w,'name',v);w.focus(ch,'renamed');w.focus(v,'twice')
  if case=='count':getfield(w,'param2','2')
  elif case=='rows':getfield(w,'param5','2')
  elif case=='suppress':toggle(w,'Suppressed')
  elif case=='keep':toggle(w,'Keep the original feature')
  elif case=='only':
   w.press('Delete');w.show('plan');w.press('Delete Linear Pattern 1 only')
  else:w.press('Remove Feature')
  w.stable();w.show('action');w.focus(ch,'gone'); w.press('Undo');w.focus(ch,'undo');w.press('Redo');w.focus(ch,'redo')
  z=w.write('saved')
 checkback(z,lab,ch,control)
if __name__=='__main__':
 for entry in sys.argv[1:]:
  for case in entry.split(','):
   try:side(case.removeprefix('parent-'),case.startswith('parent-'))
   except Exception:traceback.print_exc()
