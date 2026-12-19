from pairs4 import *
def twofile():
 return json.loads((D.parent/'fifth/windows/r5-repeat200-size-after/saved.json').read_text())
def pilot(w,mode):
 start(w)
 if mode=='pt':w.press('Pick');w.click(757,278)
 w.grab('ready')
 readextra(w,'pilot');w.save()
def run(w,held,f,old,op):
 fixed(w)
 size=next(n for n in w.nodes() if n['path'].endswith('.sketch_size'))
 value=valueNode(w)
 if f=='size':w.hit(size)
 target=size if f=='size' else value
 if op=='drag':w.grab('pre')
 w.enter(old,f,None)
 def key(k,*args):w.rc('key','c='+k,*args)
 def text(t):
  for c in t:w.text(c,True)
 def edit(t):
  w.hit(target,fast=True);key('KeyA','logo=1');text(t)
 key('ReturnKey')
 if not held:idle(w);readextra(w,'received')
 if op.startswith('insert'):
  offset={'left':5,'mid':14,'end':None}[op.split('_')[1]]
  w.click(*pos(target,offset),fast=True);text(op.split('_')[2])
 elif op=='drag':
  x,y=pos(target,4)
  for k,off in [('down',0),('move',5),('move',9),('up',9)]:w.rc('mouse','k='+k,'x='+str(x+off),'y='+str(y),'b=0')
  text('3')
 elif op.startswith('multi'):
  _,second,third=op.split('_')
  if second=='escape':key('Escape')
  else:
   edit(second);w.state('sent2');key('Tab')
  if not held:idle(w);readextra(w,'delivered2')
  if third=='escape':key('Escape')
  elif third!='end':edit(third);w.state('sent3');key('Tab')
 elif op in ['bk','bk9','left','right','down','home']:
  key({'bk':'Backspace','bk9':'Backspace','left':'ArrowLeft','right':'ArrowRight','down':'ArrowDown','home':'Home'}[op])
  if op!='bk':text('9')
 elif op=='replace':edit('40')
 elif op=='bare':text('40')
 else:raise ValueError(op)
 readextra(w,'early');idle(w)
 until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'all input answered')
 readextra(w,'after')
 w.save()
def pair(f,op,t='12'):
 for held in [False,True]:
  probe('-'.join(['early' if held else 'late',f,t,op]),heavy(200),run,held,f,t,op)
if __name__=='__main__':
 for group in sys.argv[1:]:
  if group=='pilot':
   for mode in ['pt','labels']:probe('pilot-'+mode,heavy(200) if mode=='pt' else twofile(),pilot,mode)
  for field in ['size','value']:
   if group=='caret':
    for k in ['insert_end_5','insert_end_40','insert_left_40','insert_mid_3','bare','replace','drag']:
     pair(field,k)
   if group=='multi':
    for old,which in [('12','40_44'),('12','13_40'),('44','12_40'),('44','40_12'),('12','40_escape'),('12','escape_40'),('12','40_end'),('44','12_end')]:pair(field,'multi_'+which,old)
   if group=='arrows':
    for v in ['bk','bk9','left','right','home']:pair(field,v)
