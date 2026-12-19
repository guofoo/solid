from sweep import *
def follow(w,m):
 if m.startswith('angle') or m.startswith('arc'):
  kind='angle' if m.startswith('angle') else 'arc'
  w.press('Sketch Top');draw(w,kind);place(w,kind,'T');w.state('ask');w.enter(m[len(kind):]);w.save();return
 if m=='fillet':
  w.press('Sketch Top');w.press('Line')
  for a in [(0,0),(60,0),(60,40),(0,40),(0,0)]:w.at(*a)
  w.press('Pick');w.at(60,0);w.press('Sketch Fillet');w.state('default')
  w.at(60,40);w.size();w.enter('7','size',None);w.press('Sketch Fillet');w.state('typed fillet')
  w.save();return
 if m=='typedline':
  w.press('Sketch Top');w.press('Line');w.at(-40,20);w.rc('mouse','k=move','x=598','y=384','wait=1')
  w.size();w.enter('25','size');w.key('Escape');w.state('kept');w.save();return
 if m.startswith('ref'):
  k='refround' if m=='refround' else 'ref'
  setup(w,'face',k,'T');
  if k=='refround':w.at(42,18)
  w.state('reference');w.press('Pick');w.key('Escape')
  ready(w);w.at(*(spec[k][1] if k=='refround' else (0,34)),dbl=True);w.state('reference double');w.text('7');w.state('digits');w.key('ReturnKey');w.state('return');w.save();return
 if m in ['held1','held2','held3']:
  w.press('Sketch Top');w.press('Line')
  w.at(20,20);w.at(20,40);w.key('Escape');w.press('Pick');w.at(20,20);w.press('Fix');w.press('Pick');w.key('Escape')
  w.press('Dimension');w.at(20,40);w.at(0,0);s=w.state('ask')
  if s['value']:
   w.enter('12',key={'held1':'ReturnKey','held2':'Tab','held3':None}[m])
   if m=='held3':w.at(-60,-60);w.state('click')
   w.grab('after')
  w.save();return
 if m in ['stale','fresh','reselect','digit','label','hover','dbl','dblbad','afterSave']:
  w.press('Sketch Top');w.press('Circle');w.at(-30,-30);w.at(-20,-30)
  w.press('Line');w.at(20,20);w.at(30,20);w.key('Escape')
  w.press('Dimension');w.at(-30,-20);w.state('circle')
  if m=='fresh':w.key('Escape')
  if m=='reselect':w.enter('24',key=None)
  if m=='afterSave':w.enter('20',key=None);w.save('first')
  if m in ['dbl','dblbad','label','hover']:
   w.at(25,20);w.at(25,12);w.state('second')
   w.enter('0' if m=='dblbad' else '12',key=None)
   if m=='hover':w.rc('mouse','k=move','x=580','y=520','wait=1')
   w.at(-21.23,-21.23,dbl=m!='label');s=w.state('reopen');w.grab('circleagain')
  else:
   w.press('Pick');w.at(55,36);w.state('off');w.at(-19.48,-19.48) if m=='reselect' else w.at(-21.23,-21.23);w.state('on')
  w.text('9');s=w.state('num')
  if s['focus']=='Value':w.key('ReturnKey');w.state('ret')
  w.save();return
 if m=='row':
  w.line();w.press('Pick');w.at(25,20);w.press('Dimension');w.enter('12',key=None)
  w.click(93,189);w.state('tree');w.save();return
 if m=='neg':
  w.line();w.place();w.enter('-5',key=None);w.at(-40,40);w.state('else');w.save();return
 if m=='restore':
  w.line();w.place();w.enter('0');w.enter('16');w.save();return
 if m=='heldBlank':
  w.line();w.place();w.size();w.enter('0','size');w.state('refused');w.save();return
 if m=='clicksave':
  w.line();w.place();w.enter('12',key=None);w.save('first');w.state('still');w.text('3');w.state('digit');w.save();return
 if m=='sizeEsc':
  w.line();w.place();w.size();w.enter('12','size',None)
  for i in range(3):w.key('Escape');w.state('esc'+str(i+1))
  w.save();return
 if m=='sizeblur':
  w.line();w.place();w.size();w.enter('12','size',None);w.press('Circle');w.at(-20,-20);w.state('start');w.at(-10,-20);w.state('drawn');w.save();return
 raise Exception(m)
if __name__=='__main__':
 for m in sys.argv[1:] or 'angle0 angle180 angle360 arc0 fillet typedline ref refround held1 held2 held3 stale fresh reselect digit label hover dbl dblbad afterSave row neg restore heldBlank clicksave sizeEsc sizeblur'.split():
  try:
   with session(os.environ.get('PREFIX','extra')+'-'+m,stock('face',m) if m.startswith('ref') else None) as w:follow(w,m)
  except Exception:traceback.print_exc()
