from probes3 import *
def queue(w,field,action,during=True,prior='12'):
 fixed(w)
 if field=='size':w.size()
 if action in ['Save','Line','Finish Sketch','Undo','Fit']:node=w.button(action)
 w.enter(prior,field,None)
 w.rc('key','c=ReturnKey')
 if not during:idle(w);w.state('settled')
 if action!='after':w.text('4',True);w.text('0',True)
 if action in ['space','after']:w.click(950,354,fast=True)
 elif action=='circle':w.click(435,417,fast=True)
 elif action=='cmd':w.rc('key','c=KeyS','logo=1')
 elif action!='none':w.hit(node,fast=True)
 w.state('early');idle(w)
 if action in ['Save','cmd']:
  until(w.bar,lambda b:'Saved' in b,'queued Save');snap(w,'first')
 w.state('after')
 if action=='after':w.text('8');w.state('eight');w.click(435,417);w.state('placed')
 w.save()
if __name__=='__main__':
 for action in sys.argv[1:]:
  for f in os.environ.get('FIELDS','size value').split():
   n=int(os.environ.get('CURVES','200'))
   during='SERIAL' not in os.environ
   probe('queue'+str(n)+'-'+f+'-'+action.replace(' ',''),heavy(n),queue,f,action,during)
