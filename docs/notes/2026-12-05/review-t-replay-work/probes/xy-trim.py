from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'open')
press('Sketch 1');press('Edit Sketch');press('Trim')
for pair in os.environ['XY_LIST'].split():
 x,y=map(float,pair.split(','));point(x,y);status()
save(name+'.solid',name+'-saved')

