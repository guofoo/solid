from target3 import *
from canvas3 import omitted
from pilots import ordinary
from more3 import part,empty
original_probe = probe
def probe(tag,*args):
 if not (D/"windows"/(os.environ["PREFIX"]+"-"+tag)/"saved.json").is_file():original_probe(tag,*args)
def testold(w):
 w.line();w.press('Line');w.size();w.enter('18','size',None)
 w.press('Dimension');w.state('changed');w.at(25,20);w.at(25,12);w.state('placed');w.save()
if __name__=='__main__':
 for control in sys.argv[1:]:
  os.environ['APP']=str((D/(control+'Solid')).resolve())
  assert P(os.environ['APP']).is_file()
  os.environ['PREFIX']=control
  probe('change',None,testold)
  for f in ['size','value']:
   for a in ['after','space','circle','none','Save','Line','Finish Sketch']:
    probe('queue200-'+f+'-'+a.replace(' ',''),heavy(200),queue,f,a)
   for act in ['blank','both','fieldspace','fieldcircle','field']:
    probe('target200-'+f+'-'+act,heavy(200),target,f,act,False,'ReturnKey')
  for wk in [True,False]:
   for pre in ['label','fit']:
    for t in ['-3','abc','a3']:probe('canvas-'+str(wk)+'-'+pre+'-'+t+'-ReturnKey',big() if wk else None,omitted,wk,pre,t,'ReturnKey')
   probe('edit'+str(wk),big() if wk else None,ordinary,wk,'12.3456789','empty')
  for tool in ['Line','Circle','Rectangle']:
   for a in ['ret','click']:probe(tool+a,big(),drawing,tool,a)
  for cap in ['Depth','Ø60']:probe('feat'+cap,None,part,cap)
  for f in ['value','size']:probe('empty'+f,big(),empty,True,f,'change')
  for wk in [True,False]:
   for by in ['Tab','click','cmd','save','close']:
    for t in (['-3','abc','a3'] if control=='main' else ['-3']):
     probe('canvas-'+str(wk)+'-label-'+t+'-'+by,big() if wk else None,omitted,wk,'label',t,by)
  for key in ['ReturnKey','Tab']:
   for n in [64,200]:probe('repeat'+str(n)+'-'+key+'-blank',heavy(n),target,'size','blank',False,key)
  from all3 import target as select_all_target
  for act in ['field','fieldspace','fieldcircle']:
   probe('all-'+act,heavy(200),select_all_target,'size',act,False,'ReturnKey')
