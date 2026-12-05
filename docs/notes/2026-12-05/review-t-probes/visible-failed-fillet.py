from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Fillet 1"' in t,'designer’s Fillet 1')
press('Fillet 1')
t=waitfor(lambda t:'volume 24131.42 mm3' in t or 'volume 24131.420 mm3' in t,'visible stock of the failed 3 mm fillet')
(out/(name+'-result.ui')).write_text(t)
print('\n'.join(l for l in t.splitlines() if 'volume ' in l or '3 mm fillet' in l or 'Showing ' in l),flush=True)

