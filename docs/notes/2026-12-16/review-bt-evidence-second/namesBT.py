from otherdoors import *
def collision(width,first,main=False):
 d=json.loads(two_boxes().read_bytes())
 names=['The housing that ho'+midname+'g plate'for midname in ['lds the motor mountin','lds the long bearin']]
 for i,n in zip(d['items'],names):i.update(part_name=n,visible=False)
 src=R/'collision.solid';src.write_text(json.dumps(d))
 with window('collision'+str(width)+str(first),src,width,main)as w:
  for i,n in enumerate(names):
   if first:w.press('Sketch on Face')
   w.row('Box '+str(i+1))
   if not first:w.press('Sketch on Face')
   w.snap('words'+str(i));w.frame('words'+str(i))
   print('COLLISION',w.folder.name,i,w.status(),flush=True)
   w.key('Escape');w.quiet()
  w.toggle_part(names[0]);w.snap('shown');w.press('Sketch on Face');w.resize(1320);w.quiet();w.front();mid(w);w.snap('after')
  print('WHICH',w.folder.name,[(v['name'],v.get('visible'),v.get('pick_names'))for v in json.loads(w.save('after'))['items']])
def lengths(width):
 with window('lengths'+str(width),BOX,width)as w:
  for j,name in enumerate(['W'*26,'W'*27,'W'*28,'W'*118,'目'*56,'🟩'*56,'A…B'+'M'*26+'…colour','W'*36,'W'*37,'W'*47,'W'*48]):
   w.row('Box 1');w.type_field('name',name);w.quiet()
   w.key('Escape');w.quiet();w.press('Sketch on Face');w.row(name);w.snap('row'+str(j));print('ROW',width,j,len(name),w.status())
   w.key('Escape');w.row(name);w.type_field('name','Box 1');w.key('Escape');w.quiet()
   head=next(n['name'] for n in w.buttons() if 'object_list' in n['path'])
   w.row(head);w.type_field('name',name);w.quiet();w.key('Escape');w.quiet();w.toggle_part(name);w.quiet()
   w.press('Sketch on Face');w.row('Box 1');w.snap('hidden'+str(j));print('NAME',width,j,len(name),w.status(),flush=True)
   if width==483:w.frame('hidden'+str(j))
   w.key('Escape');w.toggle_part(name);w.quiet()
def tree(width,angle):
 d=json.loads((R/'newalmost/created.solid').read_bytes())
 if angle:d['items'][1]['pattern']['angle']=360.
 name='Mount flange for the bearing at the far side of the assembly with an extra long name'
 d['items'][1]['name']=name
 src=R/'tree.solid';src.write_text(json.dumps(d))
 with window('tree'+str(width)+str(angle),src,width)as w:
  w.row(name);w.snap('selected')
  b=w.find_button(name);x,y,a,h=b['bounds']
  w.rc('mouse','k=move','x='+str(int(x+5)),'y='+str(int(y+h/2)),'wait=1')
  w.snap('hover');w.frame('hover')
  print('TREE',width,angle,[(n['role'],n.get('text')or n.get('name'),n['bounds'])for n in w.nodes()if 'object_list' in n['path'] and (n['role']=='button'or n.get('text'))])
  if width==1320:
   for i,value in enumerate(['360.0000004','359.9999996' if angle else '360']):
    w.type_field('param4',value);w.snap('edit'+str(i));w.save('edit'+str(i))
   for action in ['Undo','Redo','Measure']:
    w.press(action);w.snap(action)
   w.press('Top');w.press('Fit');w.quiet();mid(w,-225,20);w.snap('pick')
if __name__=='__main__':
 batch([(collision,(width,b))for width in [483,760,1320]for b in [True,False]]+[(collision,(483,True,True))]+[(lengths,(w,))for w in [483,760]]+[(tree,(w,full))for w in [1320,760,483]for full in [True,False]])
