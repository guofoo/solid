import json
from pathlib import Path
r=Path(__file__).resolve().parents[1];p=r.parent/'replay'
def doc(name):return json.loads((p/(name+'.solid')).read_bytes())
def put(name,j):(r/(name+'.solid')).write_text(json.dumps(j,indent=2)+'\n')
j=doc('round-release-before');sk=j['items'][0]['sketch'];sk['constraints']=[c for c in sk['constraints'] if c['id']!=2]
for c in sk['constraints']:
 if c['type']=='tangent_at':c['type']='tangent';del c['point']
j['version']=42;put('round-main-plain-input',j)
j=doc('oblique-point-related');sk=j['items'][0]['sketch'];sk['constraints']=[c for c in sk['constraints'] if not(c['type']=='point_on' and c['point']==3)]
put('hand-unheld-input',j)
j=doc('near-guide-thin');sk=j['items'][0]['sketch'];sk['curves']=[c for c in sk['curves'] if c['id']!=2]
sk['points']=[c for c in sk['points'] if c['id'] not in [3,4]]
sk['points']+= [{'id':3,'at':[12,0.25]}];put('loose-point-input',j)
j=doc('near-guide-thin');s=j['items'][0]['sketch'];s['points']+= [{'id':7,'at':[0,-19.75]},{'id':8,'at':[0,.25]},{'id':9,'at':[20,-19.75]}];s['next_ids'][0]=10
s['curves'][1]={'id':2,'number':1,'type':'arc','center':7,'start':9,'end':8,'clockwise':False,'construction':True};put('guide-arc-input',j)
