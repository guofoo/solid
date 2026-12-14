import re,sys
S=sys.argv[1]; merged=sys.argv[2]
b,o,t=[open(f'{S}/{n}.txt').read().splitlines() for n in ('base','ours','theirs')]
m=open(merged).read().splitlines()
assert len(m)==len(b)==96
fig=lambda l: re.findall(r'-?\d+\.\d+|\(\d+\.\d+\)', l.split(' | ')[3])
mine=re.compile(r'(Sketch [23]: The edge Extrude 1 edge \(Arc [12] / top\) ended at [^;]*; the edge is [0-9.]+ mm now)( ; )?')
theirs_change=re.compile(r', (edge at Extrude 1 (top|bottom) / Extrude 3 Circle 1|Extrude 1 edge \(bottom / Arc 1\))(?=\. A 3 mm fillet)')
bad=0
for i,(x,y,z,w) in enumerate(zip(b,o,t,m),1):
    if fig(w)!=fig(x) or fig(w)!=fig(y) or fig(w)!=fig(z): print('FIGURE MOVED', i); bad+=1
    # against ours: may differ only by main's words
    if w!=y:
        if theirs_change.sub('',w)!=y: print('line',i,'differs from ours beyond main'); bad+=1
        else: print('line',i,'vs ours: main\'s words only (the fillet failure names its edge)')
    if w!=z:
        s=re.sub(r' \| says: $','',mine.sub('',w).replace('says:  ;','says:'))
        if s!=z: print('line',i,'differs from main beyond ours'); bad+=1
        else: print('line',i,'vs main: refsay1\'s free-plane sentences only')
print('figures compared on',len(m),'lines; faults',bad)
