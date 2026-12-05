from pathlib import Path
from math import pi
import json
r=Path(__file__).resolve().parents[1];d=r/'tubes';d.mkdir(exist_ok=True)
refs={}
for thick in [.00016,.00022,.0003,.0004,.001,.003]:
 a=json.loads((r.parent/'parts/replay-cross.solid').read_text());R=20;h=40;rr=R-thick;dx=thick*.23
 i,j=a['items'][:2];i['shape'].update(radius=R,height=h);j['shape'].update(radius=rr,height=h+2);j.update(position=[dx,0,0],rotation=[0,0,0])
 name='tube-'+str(thick);(d/(name+'.solid')).write_text(json.dumps(a,indent=2))
 refs[name]=dict(v=pi*h*thick*(2*R-thick),area=2*pi*(R+rr)*h+2*pi*thick*(2*R-thick),x=-dx*rr**2/(thick*(2*R-thick)),y=0,z=0)
(r/'tubes.json').write_text(json.dumps(refs,indent=2));(r/'tubes.list').write_text(''.join('T/'+k+'\t'+str(d/(k+'.solid'))+'\t-\t'+str(v['v'])+'\n' for k,v in refs.items()))
