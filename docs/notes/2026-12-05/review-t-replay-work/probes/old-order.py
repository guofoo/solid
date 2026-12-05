from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch Top"' in t,'blank')
press('Sketch Top');press('Circle');point(0,0);field(0,'20')
press('Line');point(-24,16);point(24,12);key('Escape');press('Pick')
press('Tangent');point(14,13);status();point(-10,0);status();save(name+'.solid',name+'-saved')

