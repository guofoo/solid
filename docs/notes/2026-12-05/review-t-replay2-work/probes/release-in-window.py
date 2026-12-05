from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'open')
press('Sketch 1');press('Edit Sketch')
press('Point on: Point 3, Circle 1');key('Delete');status();snap(name+'-removed')
press('Diameter 1 = 20 mm');field(2,'12');status();snap(name+'-resized')
save(name+'.solid',name+'-saved')

