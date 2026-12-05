from window import *
n=os.environ['REVIEW_NAME'];waitfor(lambda t:'button "Sketch 1"' in t,'sketch')
press('Sketch 1');press('Edit Sketch');save(n+'.solid',n+'-pre')
press('Point on: Point 3, Circle 1');key('Delete');status();save(n+'.solid',n+'-converted')
for command,suffix in [('Undo','undone'),('Redo','redone')]:
 press(command);status();save(n+'.solid',n+'-'+suffix)
