from read7 import *
for k in ['Chamfer','Hole','UpToFace','Fillet','SketchExtrude','Shell','Plane']:
 for t in ['head','main']:
  p=E/'parts'/(k+'-'+t+'-before.solid')
  items=data(p)['items']
  row=next(i['name'] for i in reversed(items) if any(i.get('pick_names',[])) and i['name'] not in ['Extrude 2','Extrude 1'] and ('mirror' not in i and 'pattern' not in i))
  repeat=next(i['name'] for i in reversed(items) if 'mirror' in i or 'pattern' in i)
  safely(one,'ctrl-'+k,t,p,row,repeat)
