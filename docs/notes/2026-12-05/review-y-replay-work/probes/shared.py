from window import *
n=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'file opened')
press('Sketch 1');press('Edit Sketch');press('Tangent')
for (x,y) in [(529,370),(449,370),(586,393)]:
    click(x,y);print('CLICK',x,y);status()
save(n+'.solid',n+'-tangent')
press('Trim');click(850,410);print('TRIM');status()
save(n+'.solid',n+'-trimmed')
