import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewN/probes')
from mw import *
P = ROOT/'docs/notes/2026-12-03/by-hand-8/parts'
path = WORK/'plate.solid'; shutil.copy(P/'plate-built.solid', path)

def tree(w):
    return [b for b in w.buttons() if re.match(r'(Part|Sketch|Extrude|Union|Rib|Hole|Cut|Fillet|Chamfer|Plane)( \d+)?', b)]

with opened(path, 'plate') as w:
    w.press('Chamfer 1'); print('start volume', w.exact())
    w.press('Union 1'); w.press('Delete')
    print('question', w.texts('delete'), [b for b in w.buttons() if 'Delete' in b or 'Cancel' in b])
    w.press('Delete Union 1 only')
    print('status 1', w.status())
    # Wait for the history to settle: no 'checking' and the status names the failures.
    w.settled()
    print('status 2', w.status())
    print('tree', tree(w))
    w.pressp('Fillet 1'); print('Fillet 1 panel', w.texts('volume', 'fail', 'lost'))
    w.pressp('Chamfer 1'); print('Chamfer 1 panel', w.texts('volume', 'fail', 'lost', 'pick'))
    w.pressp('Hole 1'); print('Hole 1 panel', w.texts('volume', 'fail', 'lost', 'press'))
    w.rc('grab', f'out={WORK}/plate-after-only.png')
    d = w.save(); print('saved', [i['name'] for i in d['items']])
    print('status waiting count', w.texts('waiting', 'rows'))
    # The repair it names.
    print('picked', w.pressp('Sketch 4')); print('sketch 4 panel', w.texts('fail', 'lost', 'press', 'click'))
    w.press('Edit Sketch')
    print('edit sketch', w.texts('lost', 'release', 'replace', 'click'))
    print('buttons', [b for b in w.buttons() if 'Release' in b or 'Replace' in b or 'Line' in b or 'Circle' in b or 'Arc' in b or 'Point' in b][:40])
    w.rc('grab', f'out={WORK}/plate-edit-sketch4.png')
