from drive import *
from focus import focus
import math
EMPTY=R/'empty.solid'
EMPTY.write_text(json.dumps(dict(format='solid-document',version=1,units='mm',next_id=1,items=[])))
def xy(w,u,v):
 x,y,b,h=w.nodes('canvas')[0]['bounds'];scale=min(b,h)/200
 return round(x+b/2+u*scale),round(y+h/2-v*scale)
def pt(w,u,v):w.click(*xy(w,u,v));w.quiet()
def start(w):
 w.press('Sketch Front');w.quiet()
def listfields(w):return {n['path'].split('.')[-1]:n.get('value') or '' for n in w.fields()}
def changes(a,b,p=''):
 if type(a)==dict and type(b)==dict:
  for k in sorted(set(a)|set(b)):yield from changes(a.get(k),b.get(k),p+'.'+k)
 elif type(a)==list and type(b)==list and len(a)==len(b):
  for j,(x,y) in enumerate(zip(a,b)):yield from changes(x,y,p+str(j))
 elif a!=b:yield (p,b)
def probe(w,key,vals,tag=''):
 for j,x in enumerate(vals):
  name=tag+key+str(j)
  if key not in listfields(w):print('missing',w.folder.name,key,listfields(w));break
  a=json.loads(w.doc.read_bytes())
  w.type_field(key,x);d=w.snap(name);s=w.status()
  b=json.loads(w.save(name))
  delta=list(changes(a,b))
  with (R/'edits.tsv').open('a') as f:print(w.folder.name,name,key,x,d.get(key),s.replace('\n',' '),json.dumps(delta,ensure_ascii=False),sep='\t',file=f)
  print('EDIT',w.folder.name,key,x,d.get(key),s,str(delta)[:240],flush=True)
def set5(unit='0.3in'):return ['2.123456789','0.0000005','-1.234567891','2+1/3',unit]
def feature(tag,src,row,keys,main=False):
 with window(tag,src,main=main) as w:
  w.row(row);w.snap('base');w.save('base')
  for key,vals in keys:probe(w,key,vals)
def shape(tag,main=False):
 with window(tag,EMPTY,main=main) as w:
  start(w)
  if tag in ('dim','circle-size','dim2'):
   circle=tag=='circle-size'
   w.press('Circle' if circle else 'Centre Rectangle');pt(w,0,0)
   w.type_field('sketch_size','20.123456789' if circle else '40.123456789 x 20.987654321',False)
   w.rc('mouse','k=move','x=720','y=410','wait=1');w.snap('preview');w.key('ReturnKey');w.snap('placed')
   w.press('Diameter 1 =' if circle else 'Length 1 =',True);w.snap('label');w.frame('label');a=w.save('base');focus(w,'param0');b=w.save('tab');print('DIMTAB',a==b)
   probe(w,'param0',['19.987654321','19.987654322','0.0000005','-1.234567891','2+1/3','0.3in'])
   w.press('Undo');w.snap('undo');w.press('Redo');w.snap('redo');w.frame('after')
  elif tag in ('rect','point','fillet','circ','path'):
   w.press({'path':'Path','circ':'Circle'}.get(tag,'Rectangle'))
   if tag=='path':
    for a in [(-30,-20),(30,-20),(30,20),(-20,20),(-30,-20)]:pt(w,*a)
   elif tag=='circ':pt(w,20,20);pt(w,30,20)
   else:pt(w,-30,-20);pt(w,30,20)
   w.press('Pick')
   pt(w,*({'circ':(30,20),'point':(-30,-20),'fillet':(-30,-20)}.get(tag,(10,-20))))
   w.snap('base');w.save('base');w.frame('base')
   if tag=='fillet':
    w.type_field('sketch_size','2.512345678',False);w.press('Sketch Fillet');w.snap('rounded');w.save('rounded')
   elif tag=='path':probe(w,'param0',[x+',-20; 30,-20; 30,20; -20,20' for x in set5()])
   else:
    for j in range({'point':2,'rect':4,'circ':3}[tag]):probe(w,'param'+str(j),set5())
  elif tag=='section':pass
def hole():
 with window('hole',BOX) as w:
  w.front();w.click(650,425);w.press('Hole');w.snap('base');w.save('base')
  for i in (2,3,0,1):probe(w,'param'+str(i),set5())
def section():
 with window('section',R/'built/made.solid') as w:
  w.press('Section');w.snap('base');w.save('base');probe(w,'section_offset',set5())
def creation(tag,x,main=False):
 src=TURN if tag=='axis' else BOX
 with window(tag,src,main=main) as w:
  w.front();circ=tag.startswith('sweep')
  w.press('Circular Pattern' if circ else 'Linear Pattern');w.row('Hole 1' if tag=='axis' else 'Box 1')
  if tag=='edge':w.click(650,409);w.quiet()
  w.snap('form')
  w.type_field('feature_pick_value',x);w.quiet();w.type_field('feature_pick_count','3');w.quiet()
  if circ:w.press('Y')
  w.snap('created');w.save('created')
  if circ:probe(w,'param4',['360','359.9999996']+set5('1rad'))
  if tag=='linear':
   probe(w,'param2',['3','2.999999','2.999999999','-3','2+2','3in'])
   probe(w,'param1',set5()+['0.000001'])
def combo():
 with window('combo','branch') as w:
  for row,x in [('Box 1','1.123456789'),('Cylinder 1','2.123456789')]:
   w.row(row);probe(w,'density',[x],row)
  w.row('Union 1');w.snap('union');probe(w,'density',set5())
shaft=TREE/'docs/notes/2026-12-06/by-hand-11/parts/shaft.solid'
rib=TREE/'docs/notes/2026-12-05/review-w-work/parts/rib.solid'
cases=[(shape,(k,)) for k in ['point','dim','circle-size','fillet','rect','circ','path']]+[(hole,()),(section,()),(combo,())]+[(creation,(k,v)) for k,v in [('linear','4.123456789'),('tiny','0.0000005'),('edge','4.123456789'),('sweep','120.123456789'),('axis','4.123456789')]]+[(feature,v) for v in [
 ('draft','plane','Extrude 1',[('param1',set5('1rad')),('param0',set5())]),('plane','plane','Plane 1',[('param1',set5())]),('rib',rib,'Rib 1',[('param0',set5())]),('revolve',shaft,'Revolve 1',[('param0',['359.9999996','360']+set5('1rad'))]),('radial',TURN,'Hole 1',[('param2',set5()),('param3',set5('1rad'))]),('dens',BOX,'Box 1',[('density',set5())])]]
if __name__=='__main__':batch(cases)
