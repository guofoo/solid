from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'reopened trimmed sketch')
press('Sketch 1');press('Edit Sketch');status()
press('Distance 1 = 80 mm');field(2,'100');status()
press('Diameter 1 = 30 mm');field(2,'36');status()
press('Finish Sketch');press('Extrude');press('Extrude 1')
t=waitfor(lambda t:'volume 34749.824 mm3' in t,'final volume of the resized, cleaned designer sketch')
print('\n'.join(l for l in t.splitlines() if 'volume ' in l),flush=True)
save(name+'.solid',name+'-built')

