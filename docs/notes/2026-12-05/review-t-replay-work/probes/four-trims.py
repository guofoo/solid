from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'original designer’s sketch')
press('Sketch 1');press('Edit Sketch');press('Trim')
for n,(x,y) in enumerate([(530,450),(825,450),(454,427),(882,427)],1):
    click(x,y);status();snap(name+f'-cut{n}')
save(name+'.solid',name+'-saved')

