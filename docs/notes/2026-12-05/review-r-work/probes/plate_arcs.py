import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewN/probes')
from mw import *
path = WORK/'plate.solid'   # saved by p1_plate.py right after Delete Union 1 only
with opened(path, 'plate-repair') as w:
    w.settled()
    print('reopened status', w.status())
    w.pressp('Sketch 4'); w.press('Edit Sketch')
    for x, y in [(501, 410), (798, 410)]:
        w.click(x, y)
        print('clicked', x, y, w.status())
        print('release?', [b for b in w.buttons() if 'Reference' in b])
        w.press('Release Reference')
        print('released', w.status())
    w.press('Finish Sketch')
    w.settled()
    print('after finish', w.status())
    print('tree', [b for b in w.buttons() if re.match(r'(Sketch|Extrude|Rib|Hole|Cut|Fillet|Chamfer) \d', b)])
    w.pressp('Hole 1'); print('Hole 1 panel', w.exact('hole exact'), w.texts('fail', 'lost'))
    w.pressp('Chamfer 1'); print('Chamfer 1', w.texts('fail', 'lost', 'volume'))
    w.rc('grab', f'out={WORK}/plate-repaired.png')
    d = w.save(); print('saved', [i['name'] for i in d['items']])
