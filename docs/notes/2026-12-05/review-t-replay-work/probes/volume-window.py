from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Extrude 1"' in t,'Extrude 1')
snap(name+'-on-open')
press('Extrude 1')
tree=waitfor(lambda t:'volume ' in t and 'checking exact geometry' not in t,'final volume')
print('\n'.join(l for l in tree.splitlines() if 'volume ' in l or 'adjusted' in l),flush=True)
save(name+'.solid',name+'-saved')

