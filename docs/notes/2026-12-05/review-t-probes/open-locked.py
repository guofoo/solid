from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
tree=waitfor(lambda t:'damaged' in t or 'button "Extrude 1"' in t,'open result for fixed tangent')
snap(name+'-result')
print('\n'.join(l for l in tree.splitlines() if 'damaged' in l or 'could not open' in l.lower() or 'Extrude 1' in l),flush=True)

