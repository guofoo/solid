from extra4 import *
def again(w,held):
 start(w);w.press('Pick');w.click(704,377,dbl=True)
 w.enter('12','value',None);w.rc('key','c=ReturnKey')
 if not held:stable(w);w.state('settled')
 w.rc('mouse','k=click','x=950','y=354','b=1','wait=1')
 w.state('pressed');stable(w);w.state('answered')
 w.grab('popup');w.click(988,368);w.state('fit');w.grab('fit')
 w.key('Escape');w.state('closed');savekey(w);w.save()
for name in ['branch','main']:
 if name=='main':os.environ['APP']=str(D/'mainSolid')
 os.environ['PREFIX']='menu'+name
 for h in [True,False]:probe('held'+str(h),twofile(),again,h)
