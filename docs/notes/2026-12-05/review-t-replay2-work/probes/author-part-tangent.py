from window import *
n=os.environ['REVIEW_NAME'];waitfor(lambda t:'button "Sketch 1"' in t,'sketch');press('Sketch 1');press('Edit Sketch')
rc('ui','act','q=role=check_box name="Marks"','toggle','wait=1')
press('Pick');press('Tangent')
for x,y in [(680,450),(680,275),(620,450)]:
 click(x,y);status()
snap(n+'-related');save(n+'.solid',n+'-related')
