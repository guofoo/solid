from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
waitfor(lambda t:('Opened '+name+'.solid') in t or 'button "Sketch 1"' in t,'named document opened')
save(name+'.solid',name+'-noedit')

