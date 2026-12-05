from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
t=waitfor(lambda t:'button "Sketch 1"' in t or 'could not open' in t.lower() or 'newer' in t.lower(),'document open outcome')
snap(name+'-open')
if 'could not open' in t.lower() or 'newer' in t.lower():
    print('\n'.join(x for x in t.splitlines() if 'could not open' in x.lower() or 'newer' in x.lower()));sys.exit(0)
save(name+'.solid',name+'-noedit')
if 'button "Extrude 1"' in t:
    press('Extrude 1')
    t=waitfor(lambda t:('checking exact geometry' not in t and any('volume ' in l or 'approximate:' in l or ' mm3' in l for l in t.splitlines())),'final volume')
    print('\n'.join(l for l in t.splitlines() if 'volume ' in l or ' mm3' in l or 'approximate:' in l),flush=True)
press('Sketch 1');press('Edit Sketch');status()
snap(name+'-sketch')
save(name+'.solid',name+'-saved')

