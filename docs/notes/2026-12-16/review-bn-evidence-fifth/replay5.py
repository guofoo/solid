from rows4 import *
for f in ['size','value']:
 for op in ['insert_left_40','insert_mid_40','insert_end_40','insert_end_5','insert_mid_3','replace','drag']:
  pair(f,op)
 for dest in ['row','edge','property']:
  for op in (['fast','slow','none'] if dest!='property' else ['none','fast']):
   for h in [False,True]:
    probe('-'.join(['early' if h else 'late',f,dest,op]),heavy(200),history,h,f,dest,op)
