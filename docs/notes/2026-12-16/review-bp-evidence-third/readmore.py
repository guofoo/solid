from extra import *
for tree in sys.argv[1:]:
 for case in ['lower','shrink','ordinary','end-after','rim-after','Plane-gone','Sketch-gone','Sketch-all','Plane-all','UpToFace-gone','Direction-gone','Hole-gone','Shell-gone','MirrorFace-gone','Fillet-gone','Chamfer-gone','group','partial']:
  if tree!='head' and case not in ('lower','shrink','ordinary','rim-after','Plane-gone','Sketch-all','group','end-after'):continue
  try:
   src=E/'drawings'/(case+'.solid')
   d=data(src)
   with win(src,'read-'+tree+'-'+case,{'tag':'tag','main':True,'head':False}[tree]) as w:
    rows=[i['name'] for i in d['items']]
    print('ROWS',case,rows)
    for pos,row in enumerate(rows):
     if row in rows[-3:] and any(t.startswith(row) for t in w.names):w.focus(row,'row'+str(pos))
    if case=='rim-after' and 'Sketch 1' in w.names:
     w.focus('Sketch 1','focus')
     if 'Edit Sketch' in w.names:w.press('Edit Sketch');w.stable();w.show('edit')
  except Exception:traceback.print_exc()
