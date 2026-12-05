from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'sketch')
press('Sketch 1');press('Edit Sketch');snap(name+'-before')
press('Point on: Point 3, Circle 2');key('Delete');status()
press('Diameter 2 = 10 mm');field(2,'6')
status();snap(name+'-after');save(name+'.solid',name+'-saved')

