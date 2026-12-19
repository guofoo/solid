from otherdoors import *
def collision(width,first,main=False):
 d=json.loads(two_boxes().read_bytes());d['version']=27
 names=['The housing that ho'+midname+'g plate'for midname in ['lds the motor mountin','lds the long bearin']]
 for i,n in zip(d['items'],names):i.update(part_name=n,visible=False)
 src=R/'collisionnew.solid';src.write_text(json.dumps(d))
 with window('collisionnew'+str(width)+str(first),src,width,main)as w:
  for i,n in enumerate(names):
   if first:w.press('Sketch on Face')
   w.row('Box '+str(i+1))
   if not first:w.press('Sketch on Face')
   w.snap('words'+str(i));w.frame('words'+str(i))
   print('COLLISION',w.folder.name,i,w.status(),flush=True)
   w.key('Escape');w.quiet()
  w.toggle_part(names[0]);w.snap('shown');w.press('Sketch on Face');w.resize(1320);w.quiet();w.front();mid(w);w.snap('after')
  print('WHICH',w.folder.name,[(v['name'],v.get('visible'),v.get('pick_names'))for v in json.loads(w.save('after'))['items']])
def dimensions():
 with window('changedwidth',R/'dim/param01.solid') as w:
  w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Fit');w.quiet();w.press('Pick');w.quiet()
  for j in range(2):
   w.click(560,237);w.snap('picked'+str(j))
   if 'param2' not in listfields(w):
    w.press('Horizontal: Line 1',True);w.snap('pickedagain')
   w.type_field('param2','20');w.snap('width'+str(j));w.save('width'+str(j))
   if not j:
    w.press('Length 1 =',True);w.quiet();w.edit('param0','32','longer');w.press('Pick');w.quiet()
def longboth(width,first,main):
 d=json.loads(BOX.read_bytes());d['items'][0]['position']=[100,0,0];source='Upper bracket '+('W'*135)+' end'
 d['items'][0]['name']=source
 dest=R/'namedsrc.solid';dest.write_text(json.dumps(d))
 with window('longboth'+str(width)+str(first),dest,width,main)as w:
  w.press('Circular Pattern');w.row(source)
  w.type_field('feature_pick_value','359.9999996'if first else '360');w.quiet();w.type_field('feature_pick_count','3');w.quiet();w.press('Y axis');w.snap('created');w.frame('created')
  print('LONGBOTH',width,first,main,w.status(),json.loads(w.save('created'))['items'][-1].get('pattern'))
if __name__=='__main__':batch([(collision,(width,b))for width in (483,760,1320)for b in (True,False)]+[(collision,(483,t,True))for t in (True,False)]+[(dimensions,())]+[(longboth,(width,part,main))for width in (483,760) for part in (True,False) for main in (False,True)])
