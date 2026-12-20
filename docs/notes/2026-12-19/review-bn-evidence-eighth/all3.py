from queued3 import *
def target(w,f,act,wait,key):
 fixed(w)
 size=next(n for n in w.nodes() if n['path'].endswith('.sketch_size'))
 if f=='size':w.hit(size)
 w.enter('12',f,None)
 w.rc('key','c='+key)
 if wait:idle(w);w.state('delivered')
 if act.startswith('field'):w.hit(size,fast=True);w.rc('key','c=KeyA','logo=1')
 if act in ['blank','both']:w.click(950,354,fast=True)
 if act=='placed':w.click(435,417,fast=True)
 if act.startswith('field'):w.text('4',True);w.text('0',True)
 else:w.text('8',True)
 if act in ['both','fieldcircle']:w.click(435,417,fast=True)
 if act=='fieldspace':w.click(950,354,fast=True)
 w.state('early');idle(w);a=w.state('after')
 if act in ['blank','fieldspace']:
  w.grab('focus');w.click(435,417);w.state('place')
 if act=='field':w.grab('focus')
 if act=='fieldspace' or act=='blank':w.grab('placed')
 w.save()
def control():
 for act in sys.argv[1:]:
  for f in os.environ.get('FIELDS','size value').split():
   n=int(os.environ.get('CURVES','200'))
   wait='SERIAL' in os.environ
   key=os.environ.get('SEND','ReturnKey')
   probe('target'+str(n)+'-'+f+'-'+act,heavy(n),target,f,act,wait,key)
if __name__=='__main__':control()
