from extra import *
with window('tab-draft',FIX/'hole.solid') as w:
 w.resize(1400,1260);w.row('Sketch 3');w.clickfield('name');w.replace('name','Support');w.key('Tab');w.quiet();w.key('Tab')
 for k in ['pos_x','pos_y','pos_z','rot_x','rot_y','rot_z']:
    print('focus',k,focus(w,k),w.field(k)['states'])
    if not focus(w,k):break
    a=w.read(k);w.selall();w.text('55');b=w.read(k);w.undo();c=w.read(k);w.redo();d=w.read(k)
    print(k,a,b,c,d,w.status(),w.read('name'))
    if k!='rot_z':w.key('Tab')
 result=json.loads(w.save('result'))['items'][3]
 print(result['name'],result['position'],result['rotation']);w.undo();w.quiet();print('undo',w.status())
