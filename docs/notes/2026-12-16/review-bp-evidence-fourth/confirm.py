from extra import *
for case in ('nocycle','collision','entire'):
 for control in [bool(int(sys.argv[1]))]:
  lab=('parent-' if control else '')+case
  try:
   with win(Path(os.environ["PREV"])/('inner' if case=='nocycle' else 'rename')/'before.solid',lab,control) as w:
    if case=='nocycle':
     w.focus('Mirror 1','outer');w.press('Remove Feature');w.stable();w.show('first');label='Locating lugs'
    elif case=='collision':
     w.focus('Sketch 1','sketch');getfield(w,'name','Rails East');label='Rails (owner removed) East'
    else: label='(owner removed)'
    w.focus('Linear Pattern 1','repeat');getfield(w,'name',label)
    w.focus('Chamfer 1','renamed')
    w.press(label,'Remove Feature');w.stable();w.show('action',grab=True);w.focus('Chamfer 1','gone');w.show('props',grab=True)
    w.press('Undo');w.focus('Chamfer 1','undo');w.press('Redo');w.focus('Chamfer 1','redo');z=w.write('saved')
   checkback(z,lab,'Chamfer 1',control)
  except Exception:traceback.print_exc()
