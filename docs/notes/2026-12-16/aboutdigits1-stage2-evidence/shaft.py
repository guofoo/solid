from pathlib import Path
import json,math
p=Path(__file__).parent
d=json.load(open('crates/model/tests/seed_off/by-hand-13-a-shaft.solid'))
d['items'][-1]['pattern']['spacing']=5.
(p/'parts/shaft5.solid').write_text(json.dumps(d))
R,r=14.,2.5
for n in [256,512]:
 h=math.pi/2/n
 hole=8*r*r*h*sum(math.cos((i+.5)*h)**2*math.sqrt(R*R-r*r*math.sin((i+.5)*h)**2) for i in range(n))
 stock=math.pi*(14**2*35+10**2*25)
 bevel=math.pi*(10-1/3)
 v=stock-bevel-2*hole
 print(n,stock,bevel,hole,v,v-28000)
