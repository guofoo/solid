import ui
from first import *
p=r/'parts'
def volume(w,name,label):
 w.row(name)
 wait(w.ui,lambda u:settled(u) and re.search(r'volume [0-9.]+ mm3',u),name+' volume')
 w.snap(label)
def drag(w,x,y,xx,yy):
 for a,i,j in [('move',x,y),('down',x,y),('move',xx,yy),('up',xx,yy)]:
  w.rc('mouse','k='+a,'x='+str(i),'y='+str(j),'wait=1')
def actions(w,cmd):
 w.snap('open')
 for k,c in enumerate(cmd.split()):
  step=str(k).zfill(2)
  label=step+c.replace(',','_')
  if c=='ready':wait(w.ui,lambda u:'Checking support edges' not in u and settled(u),'support edges');continue
  if c=='pic':w.snap(label,True);continue
  if c.startswith('save'):
   w.save(c);continue
  if c.startswith('v:'):
   volume(w,c[2:].replace('_',' '),label);continue
  if c.startswith('row:'):w.row(c[4:].replace('_',' '))
  elif c.startswith('key:'):w.key(c[4:])
  elif c.startswith('drag:'):drag(w,*map(int,c[5:].split(',')))
  elif ',' in c:w.click(*map(int,c.split(',')))
  else:w.press(c.replace('_',' '))
  w.snap(label)
def execute(key,source,cmd,tag=False):
 ui.b=Path(os.environ['V']) if tag else b
 src=Path(source) if source.startswith('/') else p/(source+'.solid')
 assert src.is_file(),src
 exercise(key,src,case,lambda w: actions(w,cmd))
 if 'Traceback' in (r/'checks'/(key+'.txt')).read_text():print('Review transcript',key,flush=True)
if __name__=='__main__':
 print(date())
 execute(sys.argv[1],sys.argv[2],' '.join(sys.argv[3:]),sys.argv[1].startswith('tag-'))
 print(date())
