from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch Top"' in t,'empty named document')
press('Sketch Top')
for x,diameter in [(0,'30'),(80,'20')]:
    press('Circle');point(x,0);field(0,diameter)
for a,b in [((1,15),(81,10)),((1,-15),(81,-10))]:
    press('Line');point(*a);point(*b);key('Escape')
rc('ui','act','q=role=check_box name="Marks"','toggle','wait=1')
press('Pick');press('Tangent')
for (x,y),(cx,cy) in [((40,12.5),(-15,0)),((40,12.5),(90,0)),((40,-12.5),(-15,0)),((40,-12.5),(90,0))]:
    point(x,y);point(cx,cy)
press('Pick');point(0,0);point(80,0,True);press('Dimension')
t=waitfor(lambda t:'Distance 1 = ' in t,'centre-to-centre distance control');m=re.search(r'button "(Distance 1 = [^"]+)"',t);assert m,t
press(m[1]);field(2,'80')
save(name+'.solid',name+'-pretrim')
press('Trim')
for n,x in enumerate([15,70],1):
    point(x,0);status();snap(name+f'-cut{n}')
assert '1 closed outline, area 2514.416 mm2' in ui()
save(name+'.solid',name+'-twocuts')
press('Distance 1 = 80 mm');field(2,'100')
assert '1 closed outline, area 3013.634 mm2' in ui()
press('Diameter 1 = 30 mm');field(2,'36')
assert '1 closed outline, area 3474.982 mm2' in ui()
press('Finish Sketch');press('Extrude');press('Extrude 1')
t=waitfor(lambda t:'volume 34749.824 mm3' in t,'exact resized volume')
print('\n'.join(l for l in t.splitlines() if 'volume 34749.824' in l),flush=True)
save(name+'.solid',name+'-built')

