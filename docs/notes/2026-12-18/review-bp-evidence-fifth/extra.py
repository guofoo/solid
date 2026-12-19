from replay import *
def getfield(w,where,v):
 w.read(); n=next(n for n in w.n if n['path'].endswith('.'+where) and n['value'])
 print('edit',where,n['value'],v); w.field(n['id'],v)
def toggle(w,label):
 w.read();n=next(n for n in w.n if n['name']==label)
 x,y,b,h=n['bounds']; w.xy(x+b/2,y+h/2);w.stable()
def test(case,control):
 lab=('parent-' if control else '')+case
 src=old/'linear/first.solid'
 if case.startswith('legacy'):src=old.parent/'fifth/tagFinish/made.solid'
 if case=='inner':src=old/'double-b/first.solid'
 if case=='toggle':src=old/'grid/first.solid'
 if case=='oldhole':src=old/'tag/first.solid'
 row='Linear Pattern 1'
 with win(src,lab,control) as w:
  w.focus('Chamfer 1','start')
  w.write('before')
  if case=='oldhole':return
  w.focus(row,'panel')
  if case in ('rename','odd'):
   row='copy 199 of Mirror 4' if case=='odd' else 'Locating lugs'
   getfield(w,'name',row)
   w.focus('Chamfer 1','renamed');w.write('middle');w.press(row)
  if case=='toggle':toggle(w,'Second direction')
  elif case=='cascade':
   w.press('Delete');w.show('question');print(w.names)
   choice=next(b for b in w.names if b.startswith('Delete ') and 'only' not in b and b not in ['Delete Feature','Delete Part'])
   w.press(choice);w.stable();w.show('cascade');w.write('saved');w.press('Undo');w.focus('Chamfer 1','undo');return
  else:w.press('Remove Feature')
  w.stable();w.show('removed');w.focus('Chamfer 1','gone');w.show('frame',grab=True)
  w.press('Undo');w.focus('Chamfer 1','undo')
  w.press('Redo');w.focus('Chamfer 1','redo')
  z=w.write('saved')
  if case=='rename':
   w.press('Undo');w.focus(row,'revived');getfield(w,'param1','7');w.focus('Chamfer 1','edited');w.write('edited')
 checkback(z,lab,'Chamfer 1',control)
if __name__=='__main__':
 for case in sys.argv[1:]:
  try:test(case.removeprefix('parent-'),case.startswith('parent-'))
  except Exception:traceback.print_exc()
