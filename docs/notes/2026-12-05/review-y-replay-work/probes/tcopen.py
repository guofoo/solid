from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
t=waitfor(lambda t:'button "Sketch 1"' in t or 'could not open' in t.lower(),'open')
print([l.strip()[:200] for l in t.splitlines() if 'Could not' in l])
