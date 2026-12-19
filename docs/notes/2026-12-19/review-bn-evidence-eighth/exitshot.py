from matrix import *
def ready(w):
 def read():return w.rc('ui','find','path=part_ready','json=1')
 until(read,lambda t:'Pick a support edge or face' in t or 'Part references need' in t,'part_ready support response')
def setup(w,f,k,r,fast=False):
 prepare(w,f,k)
 if stock(f,k):ready(w)
 draw(w,k)
 if stock(f,k):ready(w)
 place(w,k,('T' if r=='D' else r),fast and r!='D')
 if r=='D':
  s=w.state('seed',False)
  if not s['value']:raise Exception(s)
  w.key('Escape');w.press('Pick');w.key('Escape')
  if stock(f,k):ready(w)
  w.at(*spec[k][1],dbl=True,fast=fast)
def one(w,f,k,r,mode):
 setup(w,f,k,r,mode=='fast')
 if mode=='sample':
  s=w.state('placed');w.grab('placed')
  if s['value']:
   w.key('Escape');w.state('kept');w.grab('answer');w.key('Escape');w.state('down');w.save('initial')
   if stock(f,k):ready(w)
   double(w,k);s=w.state('double')
   if s['focus']=='Value':w.enter('12');w.grab('answered')
   else:w.grab('miss')
  else:
   w.text('5');w.state('digit');w.key('ReturnKey');w.state('refReturn')
  w.save();return
 if mode!='fast':
  s=w.state('placed',False)
  if s['focus']!='Value':raise Exception(s)
  if mode=='size':w.size()
 if mode=='escape':
  w.enter('12',key=None);w.key('Escape');w.state('kept');w.grab('answer');w.key('Escape');w.state('down')
 elif mode!='plain':
  t='40' if k=='across' else '12'
  if mode=='reject':t='abc'
  key={'save':None,'click':None,'tab':'Tab'}.get(mode,'ReturnKey')
  w.enter(t,'size' if mode=='size' else 'value',key,mode=='fast')
  if mode=='click':w.at(-46,-32);w.state('clicked')
 if mode in ('fast','tab','click','reject'):w.grab('answer')
 w.save()
 if mode in ('save','plain','size'):w.grab('answer')
if __name__=='__main__':
 for mode in sys.argv[1:]:
  for f in os.environ.get('FACES','plain face').split():
   for k in os.environ.get('KINDS',' '.join(k for k in spec if not k.startswith('ref'))).split():
    for r in os.environ.get('ROUTES','T P D').split():
     if k=='across' and r=='P':continue
     if k=='near' and r=='D' and mode=='none':continue
     name=os.environ.get('PREFIX','grid')+'-'+mode+'-'+f+'-'+k+'-'+r
     try:
      with session(name,stock(f,k)) as w:one(w,f,k,r,mode)
     except Exception:traceback.print_exc()
