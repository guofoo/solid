from window import *
n=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Extrude 1"' in t,'extruded part')
press('Extrude 1');a=waitfor(lambda t:'volume 125 mm3' in t and 'checking exact geometry' not in t,'initial final volume')
print(next(l for l in a.splitlines() if 'volume ' in l),flush=True);press('Sketch 1');press('Edit Sketch');press('Trim')
click(491,598);status();snap(n+'-cut')
press('Finish Sketch');press('Extrude 1')
t=waitfor(lambda t:'volume ' in t and 'checking exact geometry' not in t and '125 mm3' not in t,'final rebuilt volume');print(next(l for l in t.splitlines() if 'volume ' in l),flush=True);save(n+'.solid',n+'-saved')
