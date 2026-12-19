from comparisons3 import *
probe('change',None,testold)
for n in [64,100,200]:
 for key in ['ReturnKey','Tab']:
  for act in ['blank','fieldspace','fieldcircle','both']:
   probe('repeat'+str(n)+'-'+key+'-'+act,heavy(n),target,'size',act,False,key)
for n in [64,200]:
 for f in ['size','value']:
  for act in ['space','circle','after']:
   probe('repeat'+str(n)+'-'+f+'-'+act,heavy(n),queue,f,act)
