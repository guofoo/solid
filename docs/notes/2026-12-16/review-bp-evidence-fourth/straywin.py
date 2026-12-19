from extra import *
def inspect(source,label,control):
 with launch(source,label,control) as triple:
  w=W.__new__(W);w.rc,w.home,w.path=triple;w.label=label
  w.wait('open result',lambda: any(any(t in n for t in ['Could not open','Opened part.solid','needs a name','invalid named']) for n in w.txt))
  w.stable();w.show('result')
def action(case,tree):
 control=tree=='main'
 src=E/'drawings'/(case+'-extra.solid')
 label='extra-'+tree+'-'+case
 with win(src,label,control) as w:
  w.focus('Extrude 1','seed');getfield(w,'name','Raised');w.focus('Part 1','part')
  w.press('Delete');w.stable();w.show('question')
  print('choices',[b for b in w.names if 'Delete' in b])
  choice=next((b for b in w.names if b.startswith('Delete ') and b.endswith(' only')),None)
  if choice:w.press(choice);w.stable();w.show('gone')
  if 'Raised' in w.names:return
  ino=w.path.stat().st_ino;w.press('Save')
  w.wait('Save outcome',lambda:w.path.stat().st_ino!=ino or any(t in w.all for t in ['Could not save','cannot be saved','cannot save']))
  w.show('result')
  if w.path.stat().st_ino==ino:return
  copy=w.home/'saved.solid';copy.write_bytes(w.path.read_bytes())
 with win(copy,label+'-back',control) as w:
  w.focus('Plane 1' if case=='Plane' else 'Sketch 2','holder')
  w.focus('Extrude 2','waiting');z=w.write('second')
  print('EQUAL',label,copy.read_bytes()==z.read_bytes())
for tree in sys.argv[1:]:
 for case in ['Plane','Sketch']:
  try:action(case,tree)
  except Exception:traceback.print_exc()
