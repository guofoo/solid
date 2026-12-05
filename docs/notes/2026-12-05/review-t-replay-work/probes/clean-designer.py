from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'opened supplied sketch')
press('Sketch 1');press('Edit Sketch')
rc('ui','act','q=role=check_box name="Marks"','toggle','wait=1')
press('Pick')
for x in [454,882]:
    click(x,427);status()
    key('Delete');status()
save(name+'.solid',name+'-before-trim')
press('Trim')
for n,x in enumerate([530,825],1):
    click(x,450);status();snap(name+'-cut'+str(n))
save(name+'.solid',name+'-trimmed')

