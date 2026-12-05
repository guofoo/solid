from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
t=waitfor(lambda t:'button "Sketch 1"' in t or 'This Solid document is damaged' in t,'opening a two-arc main document')
snap(name+'-opened')
print('\n'.join(l for l in t.splitlines() if 'damaged' in l or 'button "Sketch 1"' in l),flush=True)
if 'button "Sketch 1"' in t:
    press('Sketch 1');press('Edit Sketch');status()

