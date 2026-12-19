from extra import *
for control in [bool(int(sys.argv[1]))]:
 lab=('parent-' if control else '')+'solidpick'
 row='Linear Pattern 1'
 d=data(Path(os.environ["PREV"])/'whole/whole.solid');d['items'].pop()
 with win(make(lab+'-seed',d),lab,control) as w:
  w.focus(row,'pattern')
  w.view('Top',math.sqrt(23600));w.hit(-12,-50);w.show('pick');assert 'Selected edge' in w.all;w.press('Chamfer')
  w.focus('Chamfer 1','standing');w.write('whole')
  w.focus('Hole 1','remove');w.press('Remove Feature');w.stable();w.show('first');w.focus('Chamfer 1','missing');w.write('one');w.press('Undo');w.focus('Chamfer 1','revived');w.press('Redo');w.focus('Chamfer 1','missingagain')
  w.focus(row,'row');getfield(w,'name','Locating lugs');w.focus('Chamfer 1','renamed')
  w.press('Locating lugs','Remove Feature');w.stable();w.show('action')
  w.focus('Chamfer 1','gone');w.press('Undo');w.focus('Chamfer 1','undo');w.press('Redo');w.focus('Chamfer 1','redo')
  z=w.write('saved')
 checkback(z,lab,'Chamfer 1',control)
