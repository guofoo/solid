from audit import *
for key in ['RU','RV']:
 source=parts/('loss-'+key+'-drawn')
 for stage in ['base','after1','undo']:
  doc=json.loads((source/(stage+'.solid')).read_text())
  f=fixture(key,'full')
  if stage=='after1':f.bounds=[40,0,80,20,0] if key=='RU' else [0,20,40,40,0]
  with window('reopen-'+key+'-'+stage,doc):
   u,v,w,h,z=f.bounds
   click(*project(f,u+13,v))
   ui=snapshot('picked')
   print(key,stage,read(ui))
   pose=save('copy')
   print('constraints same after reopen',pose['constraints']==doc['items'][0]['sketch']['constraints'])
