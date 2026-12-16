from beyond import *
def rows(w,act):
 w.press('Sketch Top');w.press('Line');w.at(-30,-40);w.at(-15,-40);w.key('Escape');w.press('Finish Sketch')
 w.line();w.place()
 w.size();w.enter('14','size',None)
 node=w.button('Sketch 1')
 if act=='double':w.hit(node,dbl=True)
 else:
  x,y,a,b=node['bounds']
  for i in range(1 if act=='single' else 2):
   w.rc('mouse','k=click','x='+str(x+a/2),'y='+str(y+b/2),'time='+str(1000+i*.1),'wait=1')
   w.state('click'+str(i))
 w.state('after')
 w.text('9');w.state('digit');w.save()
def stale(w,act):
 w.line();w.press('Line');w.at(20,40);w.at(40,40);w.key('Escape')
 w.place();w.size();w.enter('12','size',None)
 if act=='doublefirst':
  w.press('Pick');w.at(-45,18);w.at(25,18.6,dbl=True);w.state('reopened')
 else:
  w.at(30,40);w.state('next');w.at(30,55);w.state('second')
 if act!='undoValue':w.size()
 w.key('KeyZ','logo=1');w.state('undoText')
 w.key('ReturnKey');w.state('Return');w.save()
def pending(w,act):
 w.line();w.press('Dimension')
 if act=='before':w.at(25,20)
 w.size();w.enter('18','size',None)
 if act=='button':w.press('Save');until(w.bar,lambda b:'Saved' in b,'Saved noask');snap(w,'during')
 if act=='fit':w.press('Fit')
 w.state('before')
 if act!='before':w.at(25,20);w.state('line')
 w.at(25,12);w.state('placed')
 w.save()
for m in sys.argv[2:] or ['double','single','twice','doublefirst','undoSize','undoValue','before','button','none']:
 try:
  with session(sys.argv[1]+'-'+m) as w:
   if m in ['single','double','twice']:rows(w,m)
   elif m in ['doublefirst','undoSize','undoValue']:stale(w,m)
   else:pending(w,m)
 except Exception:traceback.print_exc()
