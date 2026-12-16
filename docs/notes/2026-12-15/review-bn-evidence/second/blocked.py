from worker import *
def fixture():
 d=held()
 for p in d['items'][0]['sketch']['points']:
  if p['at']==[0,0]:p['at']=[4.,4.]
  if p['at']==[20,30]:p['at']=[24.,31.]
 return d
for source in ['value','size']:
 for mode in sys.argv[2:] or ['save','Tab','size','circle','next','esc','cmd','click']:
  try:
   with session(sys.argv[1]+'-'+source+'-held-'+mode,fixture()) as w:refusals(w,'held',source,mode)
  except Exception:traceback.print_exc()
