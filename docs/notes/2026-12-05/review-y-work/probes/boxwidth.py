from window import *
n=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Box 1"' in t,'file opened')
press('Box 1');field(1,os.environ.get('WIDTH','6'))
t=waitfor(lambda t:'hecking' not in t and 'exact geometry' not in t.lower(),'rebuild')
print('AFTER');status()
for l in t.splitlines():
  if 'static_text' in l and ('Sketch' in l or 'cannot' in l or 'conflict' in l.lower()): print(l.strip()[:200])
save(n+'.solid',n+'-saved')
press('Sketch 1');print('SKETCH');status()
