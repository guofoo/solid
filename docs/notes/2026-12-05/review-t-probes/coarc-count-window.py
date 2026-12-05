from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'main-authored two-arc chain')
press('Sketch 1');press('Edit Sketch')
t=waitfor(lambda t:'degrees of freedom' in t,'two-arc chain degrees of freedom')
(out/(name+'-result.ui')).write_text(t)
print('\n'.join(l for l in t.splitlines() if 'degrees of freedom' in l or 'redundant' in l.lower() or 'Tangent' in l and 'button "Tangent:' in l),flush=True)

