from review import *
for m in ['sizecross','valueCross','stale','twoBlur','twoBad','newCircle','twoSave','sizeMore','sizeEnter','sizeHold']:
 try:
  with session(os.environ.get('PREFIX','branch')+m) as w:
   w.line();w.press('Line');w.at(20,40);w.at(40,40);w.key('Escape')
   w.press('Circle');w.at(-30,-30);w.at(-20,-30)
   w.place();w.state('first')
   if m.startswith('size'):
    w.size();w.enter('12','size',None)
    if m=='sizeHold':
     w.save('firstSave');w.state('afterSave')
    if m=='sizeEnter':
     w.key('ReturnKey');w.state('enter')
   else:w.enter('0' if m=='twoBad' else '12',key=None)
   if m=='stale':
    w.at(-40,40);w.press('Pick');w.key('Escape');w.at(25,18.6);w.state('reselect');w.text('3');w.state('digit')
   elif m in ('valueCross','twoBlur','twoBad','newCircle'):
    w.at(-30,-20);w.state('placed2');w.grab('second')
    if m=='valueCross':w.enter('17')
    if m=='newCircle':w.key('Escape');w.state('escape')
   else:
    w.at(30,40);w.state('next');w.at(30,55);w.state('placed2');w.grab('second')
    if m!='twoSave':
     w.size();s=w.state('size')
     if m=='sizeMore':w.text('3');s=w.state('more')
     w.key('ReturnKey');w.state('answer')
   w.save()
 except Exception:traceback.print_exc()
