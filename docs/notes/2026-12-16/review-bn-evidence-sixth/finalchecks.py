from confirm4 import *
for source in ['third','main']:
 os.environ['APP']=str(D/(source+'Solid'))
 os.environ['PREFIX']='check'+source
 for tool in ['Line','Circle','Rectangle']:
  for by in ['ret','click']:probe(tool+by,big(),drawing,tool,by)
 for field in ['size','value']:
  for op in ['insert_end_40','insert_left_40','insert_mid_3','insert_end_5']:
   pair(field,op)
  for op in ['row','edge','property']:
   for h in [False,True]:probe(('early' if h else 'late')+'-'+field+'-'+op+'-slow',heavy(200),history,h,field,op,'slow')
