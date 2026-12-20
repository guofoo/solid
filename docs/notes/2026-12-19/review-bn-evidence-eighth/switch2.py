from review import *
def two(w,m):
 w.press('Sketch Top')
 for a,b in [(-30,-30),(35,35)]:
  w.press('Circle');w.at(a,b);w.at(a+10,b)
 w.press('Dimension')
 for a,b in [(-30,-30),(35,35)]:w.at(a,b+10);w.state('place');w.enter('24')
 if m.startswith('pick'):w.press('Pick');w.at(-55,50)
 w.at(-19.48,-19.48,dbl=True);a=w.state('one')
 if a['focus']!='Value':w.save();return
 if 'size' in m:w.size()
 w.enter('27','size' if 'size' in m else 'value',None)
 if m.endswith('press'):
  w.rc('mouse','k=down','x=799','y=300','wait=1');w.state('press')
  w.rc('mouse','k=up','x=799','y=300','wait=1')
 else:w.click(799,300,dbl=m.endswith('double'))
 w.state('second');w.text('9');s=w.state('num')
 if s['focus']=='Value' and s['value']=='9':w.key('ReturnKey');w.state('answer')
 w.save()
for m in ['dimpress','dimdouble','dimsizepress','dimsizedouble','picksizepress','picksizedouble']:
 try:
  with session(sys.argv[1]+'-'+m) as w:two(w,m)
 except Exception:traceback.print_exc()
