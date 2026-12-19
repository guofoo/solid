from beyond import *
def grow(n=64):
 d=big();s=d['items'][0]['sketch']
 for j in range(64,n):
  h=j-64
  s['points'].append(dict(id=j+2,at=[-38+(h%30)*2.3,-28+(h//30)*1.0]))
  s['curves'].append(dict(id=j+1,number=j,type='circle',center=j+2,radius=.25))
  s['outlines'].append(dict(id=j,curves=[j+1]))
 s['next_ids']=[n+2,n+1,2]
 return d
def held():
 d=grow()
 s=d['items'][0]['sketch']
 s['constraints']=[dict(id=1,type='vertical',curve=1),dict(id=2,type='fix',point=1)]
 s['next_ids'][2]=3
 s['points'][1]['at']=[20.,37.]
 return d
def refusals(w,t,source,mode):
 if t=='held':
  start(w);w.press('Dimension');w.click(757,278);w.click(650,477);a=w.state('asked')
  if a['focus']!='Value':w.grab('miss');w.save();return
  t='12'
 else:prepare(w,True)
 if source=='size':w.size()
 w.enter(t,source,None)
 w.key('ReturnKey' if mode!='Tab' else 'Tab');idle(w);w.state('refusal')
 if mode=='size':w.size();w.state('reselect');w.key('ReturnKey');idle(w);w.state('answer')
 if mode=='circle':w.click(435,417);w.state('other');w.size();w.state('otherSize');w.key('ReturnKey');idle(w);w.state('otherRet')
 if mode=='next':w.text('9');w.state('digit')
 if mode=='esc':w.key('Escape');w.state('escape')
 if mode=='click':w.click(950,354);w.state('click')
 if mode=='cmd':savekey(w)
 w.save()
def in_flight(w,mode):
 prepare(w,True)
 if mode in ['Save','Undo','Circle','Finish Sketch']:node=w.button(mode)
 w.enter('14',key=None)
 w.rc('key','c=ReturnKey')
 if mode=='empty':w.click(950,354,fast=True)
 elif mode=='digit':w.text('9',True)
 elif mode=='Escape':w.rc('key','c=Escape')
 elif mode=='cmd':w.rc('key','c=KeyS','logo=1')
 else:w.hit(node,fast=True)
 w.state('early')
 idle(w)
 if mode in ['Save','cmd']:
  until(w.bar,lambda s:'Saved' in s,'the queued Save to finish');snap(w,'first')
 w.state('after')
 w.save()
def drive(m,prefix):
 if m=='fly':
  for act in ['empty','Save','Undo','Escape','digit','Circle','cmd','Finish Sketch']:
   tag=prefix+'-'+act.replace(' ','')
   try:
    with session(tag,grow(int(os.environ.get('TOTAL','320')))) as w:in_flight(w,act)
   except Exception:traceback.print_exc()
 elif m=='bad':
  for source in ['value','size']:
   for t in ['0','-3','abc','held']:
    for mode in (['save','Tab','size','circle','next','esc','cmd','click'] if t in ['held','0'] else ['save','size']):
     tag='-'.join([prefix,source,t,mode])
     try:
      with session(tag,held() if t=='held' else grow()) as w:refusals(w,t,source,mode)
     except Exception:traceback.print_exc()
if __name__=='__main__':drive(*sys.argv[1:])
