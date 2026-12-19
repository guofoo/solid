from checks6 import *
def sample(w,step):
 s=w.state(step,False)
 title=w.nodes()[0]['name']
 print(w.tag,step,title,s['value'],s['size'],s['focus'],s['sel'],s['bar'][:98],flush=True)
 print(step,title,file=(w.root/'titles').open('a'))
 return s
def begin(w,f='value',t='12'):
 if f!='canvas':init(w,t,f);return
 fixed(w)
 mouse(w,'down',(234,159),94.,wait=True)
 mouse(w,'up',(227,159),94.05,wait=True)
 sample(w,'canvas')
 nums(w,t)
 s=sample(w,'typed')
 assert s['value']==s['size']==t,s
def submit(w):return key(w,'ReturnKey')
def saved(w):
 stable(w);sample(w,'end')
 w.save()
def access(w,name):
 begin(w)
 field=name in ['set_value','set_text_selection','replace_text']
 scroll=name.startswith('scroll')
 node=where(w,'value') if field else next((n for n in w.nodes() if name in n['actions'].split(',')),w.button('Fit')) if scroll else w.button('Fit')
 args={'set_value':['t=34'],'set_text_selection':['from=0','to=1'],'replace_text':['from=0','to=2','t=34'],'custom':['name=bn'],'scroll':['dy=120'],'scroll_into_view':['dy=120']}
 def act():return w.rc('ui','act',name,'node='+node['id'],*args.get(name,[]),'json=1')
 submit(w)
 print('RESULT',name,node['path'],act()[:150])
 sample(w,'during');stable(w);sample(w,'answer')
 if name in ('press','replace_text','focus','set_value','set_text_selection','scroll'):
  print('RETRY',name,act()[:90]);stable(w);sample(w,'retry')
 saved(w)
def mixed(w,f,how,click,phase):
 begin(w,f)
 a=where(w,f);fit=pos(w.button('Fit'))
 if phase!='plain':submit(w)
 if phase=='late':stable(w)
 if click:mouse(w,'click',fit,100.)
 action=['type'] if how=='type' else ['act','replace_text']
 print('RESULT',w.tag,w.rc('ui',*action,'node='+a['id'],'from=0','to=2','t=34','json=1')[:150])
 nums(w,'5');sample(w,'during');stable(w);sample(w,'answer')
 w.grab('answer');saved(w)
def six(w,f,early):
 begin(w,f)
 submit(w);nums(w,'40')
 if early:mouse(w,'click',(435,417),100.)
 sample(w,'during');stable(w);sample(w,'answer')
 w.click(435,417);stable(w);sample(w,'circle');saved(w)
def bars(w,t,width,action):
 begin(w,'size',t)
 if width!=1320:
  print('resized',w.rc('resize','w='+str(width),'h=820'));stable(w)
 assert sample(w,'sender')['size']==t
 submit(w)
 if action!='type':mouse(w,'click',(width-16,801),100.)
 if action!='click':nums(w,'40')
 sample(w,'during');w.grab('during');stable(w);sample(w,'answer');w.grab('answer')
 mouse(w,'move',(width-19,805),102.,wait=True);sample(w,'hover')
 key(w,'Key4','k=up');sample(w,'up')
 w.rc('resize','w='+('1320' if width!=1320 else '1310'),'h=820');stable(w);sample(w,'redraw')
 mouse(w,'scroll',(900,360),103.,more=['dy=60'],wait=True);sample(w,'wheel');saved(w)
def writecheck(w,f,t,order):
 begin(w,f,t)
 old=w.path.read_bytes()
 title=w.nodes()[0]['name'];assert '*' in title,title
 submit(w)
 if order=='late':stable(w)
 print('Cmd-S',w.tag,key(w,'KeyS','logo=1'))
 sample(w,'during')
 if order=='late':until(w.bar,lambda b:'Saved' in b,'Cmd-S receipt')
 stable(w);a=sample(w,'answer')
 snap(w,'afterkey')
 print('DISK',w.tag,w.path.read_bytes()==old)
 w.grab('answer')
 if order=='early' and '*' in w.nodes()[0]['name'] and w.path.read_bytes()==old:
  print('CLOSE',w.rc('close'))
  def cancel():return next((n for n in w.nodes() if n['path'].endswith('.close_cancel') and n['bounds'][2]>0 and 'offscreen' not in n['states']),None)
  node=until(cancel,bool,'close prompt after Cmd-S')
  sample(w,'prompt');w.grab('prompt');w.hit(node);stable(w);sample(w,'cancelled')
 saved(w)
def boundary(w,f,kind):
 begin(w,f)
 if kind=='held':
  key(w,'ReturnKey','k=down'); key(w,'Key5');key(w,'ReturnKey','k=up')
 else:submit(w)
 if kind=='twice':
  assert w.state('recheck',False)['value']=='12'
  key(w,'ReturnKey')
 if kind in ['resize','shrink']:
  print(w.rc('resize','w='+('760' if kind=='resize' else '483'),'h=790'))
  w.grab('resized')
 if kind=='move':print(w.rc('resize','w=1150','h=680'))
 if kind=='modifier':
  for k in ['Shift','Control','Alt','Logo','Capslock']:key(w,k)
 if kind=='wheel':mouse(w,'scroll',(905,383),100.,more=['dy=95'])
 if kind=='hover':mouse(w,'move',(901,377),100.)
 if kind=='touch':
  for e in ['start','move','stop']:mouse(w,'touch',(830,351),100.,more=['id=2','phase='+e])
 if kind=='quit':sample(w,'during');return
 sample(w,'during');stable(w);sample(w,'answer')
 if kind in ['shrink','resize','move']:w.rc('resize','w=1320','h=820');stable(w)
 nums(w,'40');sample(w,'corrected');saved(w)
def second(w,t):
 start(w);w.press('Pick');mouse(w,'dblclick',(704,377),80.,wait=True)
 sample(w,'open');w.enter(t,'value',None);submit(w);nums(w,'70');sample(w,'wait')
 stable(w);sample(w,'first')
 if t=='12':w.key('Escape');stable(w);sample(w,'kept')
 mouse(w,'dblclick',(448,418),103.,wait=True);a=sample(w,'second')
 if a['value']=='2' and a['focus']=='Value':
  w.enter('16','value',None);submit(w);stable(w);sample(w,'accepted')
 saved(w)
def go(task):
 def play(fun,*args):probe(fun.__name__+'-'+'-'.join(map(str,args)),heavy(200),fun,*args)
 if task=='actions':
  for k in 'press focus replace_text set_text_selection set_value toggle expand collapse increment decrement select add_selection remove_selection show_menu dismiss custom scroll scroll_into_view'.split():play(access,k)
 if task=='replay':
  for f in ['value','size']:
   for k in ['type','direct']:
    for phase,click in [('held',True),('held',False),('plain',False),('late',False)]:play(mixed,f,k,click,phase)
 if task=='digits':
  for f in ['canvas','size','value']:
   for early in [True,False]:play(six,f,early)
 if task=='save':
  for f in ['value','size','canvas']:
   for t in ['44','12']:
    for when in ['early','late']:play(writecheck,f,t,when)
 if task=='bar':
  for width in [1320,760,483]:
   for t in ['12','44']:
    for act in ['click','type','both']:play(bars,t,width,act)
 if task=='other':
  for f in ['size','value']:
   for kind in 'held twice resize shrink move modifier wheel hover touch quit'.split():play(boundary,f,kind)
  for t in ['12','44']:probe('second-'+t,twofile(),second,t)
if __name__=='__main__':
 for group in sys.argv[1:]:go(group)
