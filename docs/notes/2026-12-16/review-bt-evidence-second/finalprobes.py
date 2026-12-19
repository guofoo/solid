from fieldsBT import *
from exercise import narrow,opened,mid
def creation360(main):
 with window('newalmost',BOX,main=main) as w:
  w.row('Box 1');w.edit('pos_x','100','move')
  w.key('Escape');w.press('Circular Pattern');w.row('Box 1')
  w.type_field('feature_pick_value','359.9999996');w.quiet();w.type_field('feature_pick_count','3');w.quiet();w.press('Y axis')
  w.snap('created');w.save('created')
  w.press('Top');w.press('Fit');w.quiet();w.frame('almost')
  probe(w,'param4',['360','360.0'])
  w.press('Fit');w.quiet();w.frame('full')
def old(main):
 data=json.loads((R/'point/base.solid').read_bytes());s=data['items'][0]['sketch']
 s['constraints'].append({'id':5,'type':'distance','a':1,'b':3,'value':math.hypot(60,40)})
 s['next_ids'][-1]=6
 p=R/'oldfile.solid';p.write_text(json.dumps(data))
 with window('old',p,main=main) as w:
  w.snap('opened')
  w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Distance 1',True);w.snap('value');w.frame('value')
  a=w.save('pre');focus(w,'param0');b=w.save('post')
  print('OLD',a==b,json.loads(b)['items'][0]['sketch']['constraints'][-1])
  probe(w,'param0',['-1.234567891','72.1110256'])
def previous(main):
 d=json.loads(BOX.read_bytes());d['next_id']=3
 d['items'].append(dict(d['items'][0],id=2,name='Box 2',visible=False,position=[100,0,0]))
 p=R/'twobox.solid';p.write_text(json.dumps(d))
 with window('previous',p,main=main) as w:
  w.front();mid(w);w.snap('picked');w.row('Box 2');w.snap('clicked');w.press('Sketch on Face');w.snap('pressed')
def longname(main,width):
 with window('long'+str(width),BOX,width,main) as w:
  w.row('Part 1');name='The housing that holds the long bearing on the left side of the assembly with the lubricator and the motor mounting plate'
  w.type_field('name',name);w.snap('renamed');w.key('Escape');w.quiet()
  w.toggle_part(name);w.quiet();w.press('Sketch on Face');w.row('Box 1');w.snap('words');w.frame('words')
def rad(main):
 with window('radcross',R/'rad.solid',main=main) as w:
  w.row('Hole 1');w.save('base')
  for k in ['param2','param3']:
   for j,x in enumerate(['2.123456789','0.0000004','0.0000005','3.456789123']):
    w.type_field(k,x);r.until(lambda:w.status().startswith(('Angle ','From end ')),'cylinder receipt for '+k)
    t=k+str(j);w.snap(t);b=w.save(t)
    print('ROUND',main,k,x,json.loads(b)['items'][-1]['hole']['cylinder'])
if __name__=='__main__':
 batch([(fn,(m,)) for fn in (creation360,old,previous,rad) for m in (False,True)]+[(longname,(m,z)) for z in (483,760) for m in (False,True)]+[(narrow,(760,b,k,True)) for b in (True,False) for k in ['failed','lost','roplane','failedroll']])
