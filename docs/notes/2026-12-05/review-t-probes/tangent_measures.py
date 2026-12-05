from pathlib import Path
import json,math
out=Path(__file__).resolve().parents[1]
for name in ['blank-complete','blank-built','two-cuts','resized-extrude']:
    s=json.loads((out/(name+'.solid')).read_text())['items'][0]['sketch']
    ps={p['id']:p['at'] for p in s['points']};cs={c['id']:c for c in s['curves']}
    vals=[]
    for t in s['constraints']:
        if t['type']!='tangent':continue
        l,arc=cs[t['a']],cs[t['b']]
        if l['type']!='line':l,arc=arc,l
        center=ps[arc['center']];rad=math.dist(ps[arc['start']],center)
        a,b=ps[l['a']],ps[l['b']];dx,dy=b[0]-a[0],b[1]-a[1];L=math.hypot(dx,dy)
        p=min([a,b],key=lambda p:abs(math.dist(p,center)-rad));u,v=p[0]-center[0],p[1]-center[1]
        vals.append((t['id'],abs(abs(dx*v-dy*u)/L-rad),abs(dx*u+dy*v)/L,abs(math.hypot(u,v)-rad),len({l['a'],l['b']}&{arc['start'],arc['end']})))
    print(name,'(relation ID, centre-to-line error mm, axial error mm, end radius error mm, shared IDs)',vals)

