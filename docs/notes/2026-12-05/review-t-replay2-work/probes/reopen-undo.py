from window import *
n=os.environ['REVIEW_NAME'];waitfor(lambda t:'button "Sketch 1"' in t,'reopened sketch');press('Sketch 1');press('Edit Sketch');snap(n+'-reopen');press('Undo');status();save(n+'.solid',n+'-postundo')
