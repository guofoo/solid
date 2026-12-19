from all3 import *
for prefix,wait in [('r3',False),('serial',True),('base',False)]:
 if prefix=='base':os.environ['APP']=str(D.parent/'second/mainSolid')
 os.environ['PREFIX']=prefix
 for act in ['field','fieldspace','fieldcircle']:
  probe('all-'+act,heavy(200),target,'size',act,wait,'ReturnKey')
