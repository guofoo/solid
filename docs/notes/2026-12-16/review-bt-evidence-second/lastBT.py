from fieldsBT import *
from exercise import opened,mid
import csv,ast
def actual(case,main):
 src=R/'dim/param01.solid' if case=='Value' else BOX
 with window('intent'+case,src,main=main) as w:
  if case=='Value':
   w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Length 1 =',True);key='param0';x='19.987654'
  elif case=='X':
   w.row('Box 1');w.edit('pos_x','0.0000009','move');key='pos_x';x='0'
  else:
   w.row('Box 1');w.edit('rot_x','359.9999996','move');key='rot_x';x='360'
  w.snap('old');a=w.save('before')
  w.type_field(key,'11',False);w.snap('intermediate',False);w.type_field(key,x,False);w.snap('typed',False);w.key('ReturnKey');w.snap('returned')
  b=w.save('exact');w.type_field(key,x+'.0' if '.' not in x else x+'0');w.snap('decimal');c=w.save('decimal')
  def number(z):
   item=json.loads(z)['items'][0]
   if case=='Value':return next(k['value'] for k in item['sketch']['constraints'] if k['type']=='length')
   return item['position' if case=='X' else 'rotation'][0]
  print('INTENT',case,main,number(a),number(b),number(c),a==b)
def again(tag,tool):
 t=next(t for t in csv.DictReader((E/'faces.tsv').open(),delimiter='\t') if t['window']==tag)
 with window('again'+tag+str(tool),t['fixture']) as w:
  if t['fixture']=='a-done':
   w.row('Fillet 1')
   r.until(lambda:'checking exact' not in str(w.nodes()) and any('volume ' in str(n.get('text')) for n in w.nodes()),'settled fillet')
   w.key('Escape');w.quiet()
  else:
   row=next(n for n in w.buttons() if 'object_list' in n['path'])
   w.row(row['name']);w.quiet();w.key('Escape')
  w.press(t['view']);w.quiet()
  if tool:w.press('Sketch on Face')
  w.click(*ast.literal_eval(t['click']));w.quiet()
  if not tool:w.press('Sketch on Face')
  w.snap('pick');first=w.status();w.frame('first')
  w.save('save')
  if not opened(w):
   w.press('Top' if t['fixture']!='approx' else 'Front');w.quiet()
   for x,y in [(600,360),(550,500),(650,420),(600,380),(625,480),(520,390),(650,450)]:
    w.click(x,y);w.quiet()
    if opened(w):break
  w.snap('end');print('AGAIN',tag,tool,first,opened(w),w.status())
def longend(width):
 with window('longend'+str(width),BOX,width) as w:
  w.row('Part 1');name='The housing that holds the long bearing on the left side of the assembly with the lubricator and the motor mounting plate'
  w.edit('name',name,'renamed');w.key('Escape');w.quiet();w.toggle_part(name);w.quiet();w.save('hidden')
  w.press('Sketch on Face');w.row('Box 1');w.snap('words');w.toggle_part(name);w.snap('shown')
  w.resize(1320);w.front();mid(w);w.snap('clicked');w.press('Sketch on Face');w.snap('pressed')
def failplane(main):
 with window('refuseplane','badplane',1320,main) as w:
  w.row('Plane 1');r.until(lambda:'Curve 999' in str(w.nodes()),'plane failure');w.press('Sketch on Face');w.snap('lost')
  w.key('Escape');w.row('Plane 1');w.press('Use Pick');w.front();w.frame('before')
  w.row('Extrude 1');w.snap('wrong')
  w.key('Escape');w.row('Plane 1');w.press('Use Pick');w.front();mid(w);w.snap('fixed');w.save('fixed')
  w.key('Escape');w.row('Plane 1');w.quiet();w.press('Sketch on Face');w.snap('opened')
def three():
 with window('multiple','branch') as w:
  w.row('Box 1');w.row_click('Cylinder 1',True,True);w.quiet();w.press('Sketch on Face');w.snap('multi')
  w.save('during');w.front();mid(w);w.snap('after')
if __name__=='__main__':
 batch([(actual,(kind,m)) for kind in ['Value','X'] for m in (False,True)]+[(again,(t,b)) for t in ['Exact2T','Exact5T','Exact8T','Face25T','Face06T'] for b in [True,False]]+[(longend,(483,)),(longend,(760,)),(failplane,(True,)),(failplane,(False,)),(three,())])
