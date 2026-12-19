from review import *
from extra import follow
def switch(w,mode):
 w.press('Sketch Top')
 for a,b in [(-30,-30),(35,35)]:
  w.press('Circle');w.at(a,b);w.at(a+10,b)
 w.press('Dimension')
 for a,b in [(-30,-30),(35,35)]:
  w.at(a,b+10);w.state('place');w.enter('24')
 w.press('Pick');w.at(-55,50)
 w.at(-19.48,-19.48,dbl=True);w.state('one')
 w.enter('27',key='ReturnKey' if m.startswith('return') else None)
 w.grab('targets')
 w.click(int(os.environ.get('LABELX','799')),300,dbl=mode.endswith('double'))
 s=w.state('two');w.grab('after')
 w.text('9');t=w.state('nine')
 if t['focus']=='Value' and t['value']=='9':w.key('ReturnKey');w.state('confirm')
 w.save()
for m in sys.argv[1:]:
 try:
  with session(os.environ['PREFIX']+'-'+m) as w:
   if m=='clicksave':follow(w,m)
   else:switch(w,m)
 except Exception:traceback.print_exc()
