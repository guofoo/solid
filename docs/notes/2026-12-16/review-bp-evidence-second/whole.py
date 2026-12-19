from extra import *
for control in [False,True]:
 lab=('parent-' if control else '')+'whole'
 row='Linear Pattern 1'
 with win(E/'rename/before.solid',lab,control) as w:
  w.focus(row,'start');getfield(w,'param1','50')
  w.focus(row,'spaced');toggle(w,'Whole body')
  w.focus('Chamfer 1','standing');w.write('whole')
  w.focus('Hole 1','remove');w.press('Remove Feature');w.stable();w.show('first');w.focus('Chamfer 1','missing');w.write('one')
  w.focus(row,'row');getfield(w,'name','Locating lugs');w.focus('Chamfer 1','renamed')
  w.press('Locating lugs','Remove Feature');w.stable();w.show('action')
  w.focus('Chamfer 1','gone');w.press('Undo');w.focus('Chamfer 1','undo');w.press('Redo');w.focus('Chamfer 1','redo')
  z=w.write('saved')
 checkback(z,lab,'Chamfer 1',control)
