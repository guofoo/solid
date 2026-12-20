from thirdread import *
def drawing(w,tool,submit):
 start(w);w.press(tool)
 w.click(462,580);w.rc('mouse','k=move','x=543','y='+('538' if tool=='Rectangle' else '580'),'wait=1')
 w.size();w.enter('12 7' if tool=='Rectangle' else '12','size',None)
 if submit=='ret':w.key('ReturnKey')
 else:w.click(543,538 if tool=='Rectangle' else 580)
 idle(w);w.state('made');w.key('Escape');idle(w);w.state('after');w.save()
 s=json.loads(w.path.read_text())['items'][0]['sketch'];print(w.tag,'created',s['curves'][64:],s['points'][65:],s['constraints'][1:])
def ordinary(w,wk,t,send):
 prepare(w,wk);w.key('Escape');w.press('Pick');w.at(-45,45)
 if wk:w.click(784,376)
 else:w.at(25,18.8)
 s=w.state('selected')
 if not s['value']:w.grab('label');return
 w.hit(valueNode(w));w.key('KeyA','logo=1');w.enter(t,'value',None)
 if send in ['ReturnKey','Tab']:w.key(send)
 elif send=='Save':w.save('first')
 elif send=='cmd':savekey(w)
 else:w.click(950,354)
 idle(w);w.state('after');w.save()
def wide(w,width):
 w.line();w.press('Dimension');w.at(25,20);w.size();w.enter('12.3456789012345678','size',None)
 w.at(25,12);w.state('draft')
 print(w.rc('resize','w='+str(width),'h=760','wait=1'))
 w.state('resize');w.grab('resized');w.key('ReturnKey');w.state('answer')
 w.rc('resize','w=1320','h=820','wait=1');w.save()
def slow(w,f,act):
 fixed(w)
 if f=='size':w.size()
 if act in ['Line','Save','Undo']:node=w.button(act)
 w.enter('12',f,None)
 w.rc('key','c=ReturnKey')
 if act=='space':w.click(950,354,fast=True)
 elif act=='digit':w.text('9',True)
 elif act=='esc':w.rc('key','c=Escape')
 elif act=='circle':w.click(435,417,fast=True)
 elif act=='cmd':w.rc('key','c=KeyS','logo=1')
 else:w.hit(node,fast=True)
 w.state('early');idle(w)
 if act in ['Save','cmd']:
  until(w.bar,lambda s:'Saved' in s,'the queued Save');snap(w,'first')
 w.state('after');w.save()
def heavy(n):
 d=grow(n);s=d['items'][0]['sketch'];s2=fixture()['items'][0]['sketch']
 s['points'][:65]=s2['points'];s['constraints']=s2['constraints'];s['next_ids'][2]=3
 return d
if __name__=='__main__':
 for mode in sys.argv[1:]:
  if mode=='drawing':
   for tool in ['Line','Circle','Rectangle']:
    for a in ['ret','click']:probe(tool+a,big(),drawing,tool,a)
  if mode in ['ordinary','pilot']:
   for wk in [True,False]:
    for t in (['12.3456789','0.000000001'] if mode=='ordinary' else ['14']):
     for a in (['ReturnKey','Tab','Save','cmd','empty'] if mode=='ordinary' else ['ReturnKey']):probe('edit'+str(wk)+t+a,big() if wk else None,ordinary,wk,t,a)
  if mode=='wide':
   for width in [760,483]:probe('width'+str(width),None,wide,width)
  if mode=='slow':
   for f in ['size','value']:
    for a in ['digit','esc','circle','Line','space','Save','Undo','cmd']:probe('slow-'+f+'-'+a,heavy(320),slow,f,a)
