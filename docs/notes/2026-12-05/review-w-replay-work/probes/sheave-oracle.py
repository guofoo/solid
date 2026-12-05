from pathlib import Path
from math import *
import json
r=Path(__file__).resolve().parents[1];s=(r.parent/'probes/oracles.py').read_text();exec(s[s.index('def nodes'):s.index("if __name__")]);N=nodes(80)
q=lambda f,a,b:G(f,a,b,N)
V=pi*(30*(15**2-6**2)+6*(32**2-15**2)+16*(40**2-32**2));d={};base='E/sheave-built.solid: '
def put(label,vol):
 for suffix in ['',', a million out']:d[base+label+suffix]={'v':vol}
put('the Revolve',V);V-=2*pi*20*(40-5/3);put('the groove (hand, 4 decimals)',V)
V-=30*q(lambda z:7.8-sqrt(36-z*z),-2,2);put('the keyway (hand, 4 decimals)',V)
V-=4*pi*36*6;put('the lightening holes (hand, 4 decimals)',V)
r0=1.65
def hole(flat):return 4*r0**2*q(lambda t:cos(t)**2*(sqrt(225-r0**2*sin(t)**2)-(7.8 if flat else sqrt(36-r0**2*sin(t)**2))),0,pi/2)
V-=hole(True);put('the first set screw (Up to Next into the bore) (hand, 4 decimals)',V)
V-=hole(False);put('the second set screw (hand, 4 decimals)',V)
(r/'sheave-independent.json').write_text(json.dumps(d,indent=2));print(V)
