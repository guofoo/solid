from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'sketch')
press('Sketch 1');press('Edit Sketch');press('Trim')
if 'shared' in name:
 click(530,450)
save(name+'.solid',name+'-before')
x,y=map(int,os.environ['CUT'].split(','))
click(x,y);status();snap(name+'-cut');save(name+'.solid',name+'-cut')
for cmd,k in [('Undo','undo'),('Redo','redo'),('Undo','undo2')]:
 press(cmd);status();snap(name+'-'+k);save(name+'.solid',name+'-'+k)

