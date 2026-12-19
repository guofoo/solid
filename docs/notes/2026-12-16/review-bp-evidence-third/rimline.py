from extra import *
for tree in sys.argv[1:]:
 try:
  with win(E/'drawings/rim-after.solid','dim-'+tree,{'head':False,'main':True,'tag':'tag'}[tree]) as w:
   w.focus('Sketch 1','focus');w.press('Edit Sketch');w.stable();w.show('edit')
   print('RIM',tree,[t for t in w.txt+w.names if any(k in t for k in ['Distance','Point 1','9 mm','Locating'])])
 except Exception:traceback.print_exc()
