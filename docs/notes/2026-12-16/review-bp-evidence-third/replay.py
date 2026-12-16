from probe import *
old=E.parent.parent/'review-loftnames1/sixth'
def checkback(src,lab,row,control=False):
 with win(src,lab+'-back',control) as w:
  w.focus(row,'back')
  z=w.write('second')
  print(lab,'equal',src.read_bytes()==z.read_bytes())
def close(label,control=False):
 lab=('parent-' if control else '')+label
 row='Hole 1' if label=='near' else 'Linear Pattern 1'
 with win(old/label/'part.solid',lab,control) as w:
  w.focus(row,'first'); w.show('frame',grab=True)
  w.press('Delete');w.stable();w.show('deleted');assert not any(n.startswith(row) for n in w.names)
  w.press('Undo');w.focus(row,'undo')
  w.press('Redo');w.stable();w.show('redo');assert not any(n.startswith(row) for n in w.names)
  w.press('Undo');w.focus(row,'restored');z=w.write('saved')
 checkback(z,lab,row,control)
def remove(label,control=False):
 fil='fillet' in label
 kind=label.split('-')[0]
 lab=('parent-' if control else '')+label
 src=old/kind/'first.solid'
 repeat='Mirror 1' if kind=='mirror' else 'Linear Pattern 1'
 finish='Fillet 1' if fil else 'Chamfer 1'
 if fil:
  d=data(src); d['items'].pop(); src=make(lab+'-bare',d)
 with win(src,lab,control) as w:
  if fil:
   w.view('Top',math.sqrt(5600));w.hit(*((12,0) if kind=='mirror' else (-12,-16)));w.show('pick')
   assert 'Selected edge' in w.all
   w.press('Fillet');w.stable()
  if fil:
   w.focus(finish,'made')
   param=next(n for n in w.n if n['path'].endswith('.param0') and n['value'])
   w.field(param['id'],'0.5')
  w.focus(finish,'standing');w.write('before')
  w.press(repeat,'Remove Feature');w.stable();w.show('action')
  if 'Delete '+repeat+' only' in w.names:w.press('Delete '+repeat+' only')
  w.focus(finish,'gone');w.show('frame',grab=True)
  assert not any(n.startswith(repeat) for n in w.names)
  w.press('Undo');w.focus(finish,'undo')
  w.press('Redo');w.focus(finish,'redo');z=w.write('saved')
 checkback(z,lab,finish,control)
if __name__=='__main__':
 for label in sys.argv[1:]:
  try:
   name=label.removeprefix('parent-')
   (close if name in ['close2','close3','near','pair'] else remove)(name,name!=label)
  except Exception:traceback.print_exc()
