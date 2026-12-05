from window import *
n=os.environ['REVIEW_NAME'];waitfor(lambda t:'button "Sketch 1"' in t,'file opened')
press('Sketch 1');press('Edit Sketch');press('Point on: Point 4, Line 1');status();snap(n+'-selected');waitfor(lambda t:'Checking support edges' not in t and 'checking exact geometry' not in t.lower(),'final support geometry');press('Replace Reference');snap(n+'-waiting');status()
print(rc('grab','scale=1','out='+str(out/(n+'-replace.png'))),flush=True)
if 'REVIEW_CLICKS' in os.environ:
 x,y=map(int,os.environ['REVIEW_CLICKS'].split(','));click(x,y);status();snap(n+'-replaced')
 print(rc('grab','scale=1','out='+str(out/(n+'-after.png'))),flush=True)
 press('Save');t=waitfor(lambda t:'Saved '+str(out/(n+'.solid')) in t or any(y in t.lower() for y in ['could not save','cannot save','damaged']),'save or refusal');status();snap(n+'-save')
