from chain6 import *
def replay(w,f,wherepress,how):
 p=init(w,f=f)
 fit=pos(w.button('Fit'))
 key(w,'ReturnKey')
 nums(w,'13')
 if wherepress=='between':stable(w)
 first=w.state('beforeTab')
 key(w,'Tab')
 if wherepress=='one':mouse(w,'click',fit,100.)
 if wherepress=='one':w.state('pressed')
 def read():return w.state('seen',False)
 until(read,lambda s:s[f]!='12' or 'Solving sketch' not in s['bar'],'answer to first send')
 s=w.state('solve2');w.grab('solve2')
 if wherepress=='two':mouse(w,'click',fit,100.)
 if how=='after':stable(w)
 if how=='esc':key(w,'Escape')
 elif how=='single':w.text('40',True)
 elif how=='prefix':
  nums(w,'1');w.state('prefix');stable(w);w.state('release');nums(w,'40')
 else:nums(w,'40')
 w.state('typed2');stable(w);a=w.state('finished');w.grab('finished')
 w.save()
def bypass(w,how):
 p=init(w,f='value')
 a=where(w,'value')
 target=pos(w.button('Fit'))
 key(w,'ReturnKey')
 if how!='plain':mouse(w,'click',target,100.)
 if how in ['keys','plain']:nums(w,'345')
 elif how in ['replace','partial','full']:
  new='345' if how=='full' else '34'
  print(w.tag,w.rc('ui','type','node='+a['id'],'from=0','to=2','t='+new,'json=1')[:120])
  if how=='partial':nums(w,'5')
 w.state('held');stable(w);w.state('answer');w.save()
if __name__=='__main__':
 if 'chain' in sys.argv:
  for f in ['size','value']:
   for case in ['one','none','two','between']:
    for how in ['pair','single','prefix','esc','after'] if case=='one' else ['pair','prefix']:
     probe('two-'+f+'-'+case+'-'+how,heavy(200),replay,f,case,how)
 if 'access' in sys.argv:
  for how in ['keys','plain','replace','partial','full']:probe('a-'+how,heavy(200),bypass,how)
