from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
mode=os.environ.get('REPLAY_MODE','old')
waitfor(lambda t:'button "Sketch Top"' in t,'empty named file')
press('Sketch Top');press('Circle');point(0,0);field(0,'20')
press('Line');point(6,8);point(22,-4);key('Escape');press('Pick')
rc('ui','act','q=role=check_box name="Marks"','toggle','wait=1')
save(name+'.solid',name+'-initial')
if mode=='pre':
    point(6,8);point(14,2,True);point(-10,0,True);press('Tangent');status();snap(name+'-applied')
else:
    press('Tangent');snap(name+'-prompt')
    if mode=='point':point(6,8);status()
    point(14,2);status();point(-10,0);status();snap(name+'-applied')
save(name+'.solid',name+'-related')

