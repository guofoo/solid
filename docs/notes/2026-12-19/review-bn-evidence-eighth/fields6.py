from edges6 import *
def mixed(w,action):
 p=init(w,f='value')
 a=where(w,'value')
 key(w,'ReturnKey')
 print(w.tag,w.rc('ui','type','node='+a['id'],'from=0','to=2','t=34','json=1')[:48])
 nums(w,'5');w.state('during')
 stable(w);w.state('answer');w.grab('answer')
 if action!='save':
  w.size();stable(w)
  b=w.state('check')
  if action=='return' and b['size']:
   w.key('ReturnKey')
  if action=='key':nums(w,'6')
  stable(w);w.state('used')
 w.save()
if __name__=='__main__':
 for a in ['save','return','click','key']:probe('fields-'+a,heavy(200),mixed,a)
