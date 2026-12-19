from borders import *
def change(w,b,v):
 w.focus(b,'panel-'+str(len(list(w.home.glob('*.json')))));getfield(w,'name',v)
def step(case):
 lab='flow-'+case;ch='Chamfer 1';row='Linear Pattern 1';mir='Mirror 1';control=False
 src=E/'rename/before.solid'
 if case in ['two','together','partial','reopen']:src=E/'side-double/before.solid'
 if case=='inside':src=E/'drawings/Direction-gone.solid'
 if case=='outer':
  d=data(E/'rename/saved.solid');t=copy.deepcopy(data(base/'solidpick/whole.solid')['items'][-2])
  t.update(id=6,name='Array');t['pattern']['source']=5;d['items'].append(t);d['next_id']=7;src=make(lab+'-in',d)
 def keep(stage):
  w.stable();w.show(stage)
  return write_end(w,stage)
 with win(src,lab) as w:
  keep('before')
  if case in ['inside','outer']:
   w.press('Linear Pattern 2' if case=='inside' else 'Array','Remove Feature');keep('removed')
   w.press('Undo');keep('undo');w.press('Redo');z=keep('saved')
  elif case=='again':
   w.press(row,'Remove Feature');keep('first');w.press('Undo');keep('undo')
   change(w,row,'North');keep('renamed');w.press('North','Remove Feature');keep('again')
   change(w,ch,'Bevel');keep('holder');w.press('Undo');keep('previous');w.press('Redo');z=keep('saved')
  elif case in ['partial','reopen']:
   w.press(mir,'Remove Feature');z=keep('one')
   if case=='partial':
    change(w,row,'North');keep('renamed');w.press('North','Remove Feature');keep('both')
    change(w,ch,'Bevel');z=keep('saved')
  else:
   w.press(row if case!='two' else mir,'Delete');w.stable();w.show('prompt')
   options=[b for b in w.names if b.startswith('Delete ')];print('OPTIONS',lab,options)
   if case in ['two','only']:w.press(next(b for b in options if b.endswith(' only')))
   else:w.press(next(b for b in options if b.split(' ')[1].isdigit()))
   keep('deleted');w.press('Undo');keep('undo');w.press('Redo');z=keep('saved')
 if case=='reopen':
  with win(z,lab+'-next') as w:
   change(w,row,'North');keep('renamed');w.press('North','Remove Feature');z=keep('saved')
 for src in sorted((E/lab).glob('*.solid')):
  if src.name=='part.solid':continue
  with win(src,lab+'-back-'+src.stem) as w:
   for b in [ch,'Bevel','Linear Pattern 2','Array']:
    if any(x==b or x.startswith(b+' (') for x in w.names):w.focus(b,'check');break
   sec=w.write('second');print('EQUAL',lab,src.stem,sec.read_bytes()==src.read_bytes())
 if case=='reopen':checkback(z,lab+'-next',ch)
if __name__=='__main__':
 for k in sys.argv[1:]:
  try:step(k)
  except Exception:traceback.print_exc()
