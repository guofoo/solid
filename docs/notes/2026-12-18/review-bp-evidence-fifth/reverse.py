from support import *
def focus(w,m,name='Sketch 1'):
 w.focus(name,m);print('WORDS',w.label,m,[t for t in w.txt if t.startswith(('Sketch on','Selected Sketch','Selected Drawing','Drawing:','Sketch 1:'))])
def readback(tree):
 ctrl=codes[tree];lab='made-'+tree
 with win(E/'made/before.solid',lab,ctrl) as w:
  focus(w,'before');w.press('Mirror 1','Remove Feature');focus(w,'removed');w.write('lost')
  change(w,'Box 1','Base');focus(w,'new');w.write('saved')
  for key in ['Undo','Undo','Redo','Redo']:
   w.press(key);m=key+str(len(list(w.home.glob('*.solid'))));focus(w,m);w.write(m)
 if tree=='head':return
 with win(E/'made/saved.solid',lab+'-older',ctrl) as w:
  focus(w,'opening');change(w,'Sketch 1','Drawing');focus(w,'edited','Drawing');z=w.write('saved')
 with win(z,lab+'-returned') as w:
  focus(w,'read','Drawing');v=w.write('second');print('EQUAL',lab,z.read_bytes()==v.read_bytes())
for key in sys.argv[1:]:
 try:readback(key)
 except Exception:traceback.print_exc()
