from edges6 import *
def serials(w,f,kind,second,action):
 p=init(w,f=f)
 hit=pos(w.button('Fit'))
 key(w,'ReturnKey')
 if kind=='serial':stable(w)
 nums(w,second)
 prev=w.state('prior')
 key(w,'Tab')
 if kind in ('first','firstall','split'):mouse(w,'click',hit,100.)
 if kind=='firstall':nums(w,'1')
 if kind!='all':
  def read():return w.state('pending',False)
  until(read,lambda s: s[f] != '12' or not 'Solving sketch' in s['bar'],'first answer applied')
  h=w.state('second')
  if kind=='last':mouse(w,'click',hit,100.)
  if kind=='split':stable(w)
 if action=='text':nums(w,'40')
 elif action=='esc':key(w,'Escape')
 elif action=='change':w.text('40',True)
 w.state('early')
 stable(w);w.state('after')
 w.save()
if __name__=='__main__':
 for f in ['size','value'] if 'both' in sys.argv else ['value']:
  for s in ['13','44'] if 'all' in sys.argv else ['13']:
   for k in ['first','none','last','split','firstall','serial'] if 'all' in sys.argv else ['first','none','split']:
    for action in ['text'] if 'extra' not in sys.argv else ['change','esc']:
     probe(f'chain-{f}-{k}-{s}-{action}',heavy(200),serials,f,k,s,action)
