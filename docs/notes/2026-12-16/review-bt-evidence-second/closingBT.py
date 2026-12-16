from moreBT import *
def sized(main,short):
 d=json.loads(BOX.read_bytes());d['items'][0]['position']=[100,0,0];source='Front axle mounting plate on the right hand side of the bracket supporting the upper bearings and the cover of the main housing'
 d['items'][0]['name']=source
 dest=R/'sizebase.solid';dest.write_text(json.dumps(d))
 with window('resize'+str(short),dest,1320,main)as w:
  w.press('Circular Pattern');w.row(source)
  w.type_field('feature_pick_value','359.9999996'if short else '360');w.quiet();w.type_field('feature_pick_count','3');w.quiet();w.press('Y axis');w.snap('created')
  seen=set()
  for width in range(483,774,5):
   w.resize(width);w.quiet();s=w.status()
   label=('degrees' in s,'full circle' in s or 'stops short' in s,'359.9999996' in s,'…'in s)
   if label not in seen:
    seen.add(label);w.snap(str(width));w.frame(str(width))
   print('CUT',main,short,width,s,flush=True)
   if 'degrees' in s and '…' not in s:break
  print('SIZE',main,short,json.loads(w.save('made'))['items'][-1].get('pattern'))
def moreholes():
 with window('holeturn',R/'minimumaxis/made.solid')as w:
  w.row('Linear Pattern 1')
  for j,x in enumerate(['0.0000996','0.0001','0.0001004','4.9999996','5','5.0000004']):
   w.edit('param1',x,'value'+str(j))
def repeatvalue(kind):
 with window('retab'+kind,R/'dim/param01.solid'if kind=='Value'else R/'intentX/before.solid')as w:
  if kind=='Value':
   w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Length 1 =',True);w.quiet();key='param0'
  else:
   w.row('Box 1');key='pos_x'
  v=read(w,key);a=w.save('a');clickfield(w,key);alltext(w);assert read(w,key)==v;w.key('ReturnKey')
  for i in range(4):w.key('Tab')
  w.quiet();b=w.save('b');print('REFOCUS',kind,a==b)
if __name__=='__main__':batch([(moreholes,()),(nearby,('cone',True))]+[(repeatvalue,(key,))for key in ['Value','X']]+[(sized,(m,s))for s in [True,False]for m in [False,True]])
