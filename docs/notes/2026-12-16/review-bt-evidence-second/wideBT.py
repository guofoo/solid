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
 with window('lengthretry'+str(width),BOX,width)as w:
  for j,name in enumerate(['目'*56,'🟩'*56,'A…B'+'M'*26+'…colour','W'*36,'W'*37,'W'*47,'W'*48]):
   w.row('Box 1');w.type_field('name',name);w.quiet()
   w.key('Escape');w.quiet();w.press('Sketch on Face');w.row(name);w.snap('row'+str(j));print('ROW',width,j,len(name),w.status())
   w.key('Escape');w.row(name);w.type_field('name','Box 1');w.key('Escape');w.quiet()
   head=next(n['name'] for n in w.buttons() if 'object_list' in n['path'])
   w.row(head);w.type_field('name',name);w.quiet();w.key('Escape');w.quiet();w.toggle_part(name);w.quiet()
   w.press('Sketch on Face');w.row('Box 1');w.snap('hidden'+str(j));print('NAME',width,j,len(name),w.status(),flush=True)
   if width==483:w.frame('hidden'+str(j))
   w.key('Escape');w.toggle_part(name);w.quiet()
def bore(main):
 with window('bore',R/'minimumaxis/made.solid',1320,main)as w:
  w.row('Linear Pattern 1');w.snap('seed')
  for j,val in enumerate(['0.0001496','0.0001504','0.00015']):
   w.type_field('param1',val);w.snap('now'+str(j));d=json.loads(w.save('now'+str(j)));w.snap('saved'+str(j))
   print('BORE',main,val,d['items'][-1].get('pattern'))
if __name__=='__main__':batch([(bore,(m,))for m in (False,True)]+[(lengths,(width,))for width in (483,760)])
