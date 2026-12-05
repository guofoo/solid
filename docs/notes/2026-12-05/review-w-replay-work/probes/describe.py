from pathlib import Path
import sys,json
for name in sys.argv[1:]:
 a=json.loads(Path(name).read_text());print('FILE',name)
 for i in a['items']:
  k=next(k for k in ['shape','sketch','extrude','hole','revolve','combine','fillet','chamfer','rib','mirror','pattern','plane','shell','sweep','loft'] if k in i)
  o=i[k]
  if k=='sketch':
   idx={x['id']:[round(e,6) for e in x['at']] for x in o['points']}
   lines=[]
   for outline in o['outlines']:
    edges=[]
    for cid in outline['curves']:
     c=next(x for x in o['curves'] if x['id']==cid)
     edges.append((c['type'],[idx[c[j]] for j in ['a','b','center','start','end'] if j in c],round(c['radius'],6) if 'radius' in c else None))
    lines.append(edges)
   o=(o['plane'],lines)
  print(i['id'],i['name'],k, str(o), 'pos',i['position'] if any(i['position']) else '-', 'rot',i['rotation'] if any(i['rotation']) else '-')
