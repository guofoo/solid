from extra import *
with window('placement',FIX/'hole.solid') as w:
 w.resize(1400,1260);w.row('Hole 1');w.save('first')
 def press_row(row):
    n=next(n for n in w.buttons() if 'object_list' in n['path'] and n['name'].startswith(row))
    w.rc('ui','act',f"node={n['id']}",'press','wait=1');w.quiet()
 print([(n['name'],n['path']) for n in w.buttons() if 'object_list' in n['path']])
 for k in ['pos_x','pos_y','pos_z','rot_x','rot_y','rot_z']:
    w.clickfield(k);w.replace(k,'19');press_row('Sketch 3');print(k,'attachment',w.status(),w.read(k),w.field(k)['states'])
    press_row('Hole 1');print('return',w.read(k),focus(w,k))
    if not focus(w,k):w.clickfield(k)
    w.undo();print('Z',w.read(k));w.key('ReturnKey');w.quiet()
 print('saved',[(i['name'],i['position'],i['rotation']) for i in json.loads(w.save('after'))['items']])
