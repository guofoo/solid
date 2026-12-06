from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
n=os.environ['REVIEW_NAME']
t=waitfor(lambda t:'button "Sketch 1"' in t or 'could not open' in t.lower() or 'damaged' in t.lower() or 'newer' in t.lower() or 'file version' in t.lower(),'document open outcome')
if 'button "Sketch 1"' not in t:
    print('OPEN-REFUSED', [l.strip()[:200] for l in t.splitlines() if 'static_text' in l and ('open' in l.lower() or 'damaged' in l.lower() or 'version' in l.lower())]); sys.exit(0)
save(n+'.solid',n+'-saved')
press('Sketch 1'); t=ui()
print('STATUS', [l.strip()[l.strip().find('"'):][:160] for l in t.splitlines() if 'static_text' in l and ('constrained' in l or 'edundant' in l or 'outline' in l)])
