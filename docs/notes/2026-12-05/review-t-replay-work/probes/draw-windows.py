from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
mode=os.environ.get('REPLAY_MODE','old')
waitfor(lambda t:'button "Sketch Top"' in t,'empty named file')
press('Sketch Top');press('Circle');point(0,0);field(0,'24')
press('Line');point(0,12);point(20,12);key('Escape');press('Pick')
rc('ui','act','q=role=check_box name="Marks"','toggle','wait=1')
save(name+'.solid',name+'-initial')
if mode=='pre':
    point(0,12);point(10,12,True);point(-12,0,True);press('Tangent');status();snap(name+'-applied')
else:
    press('Tangent');snap(name+'-prompt')
    if mode=='point':point(0,12);status()
    point(10,12);status();point(-12,0);status();snap(name+'-applied')
save(name+'.solid',name+'-related')

