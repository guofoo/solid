import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
# The count of waiting rows on the window: the by-hand-7 bracket with its first profile broken and a separate boss
# on its first solid's face (direct) or on Plane 1 (plane); then Delete ... only on that boss's sketch's support.
def waiting(ui): return re.findall(r'button "([^"]*\(waiting for [^)]*\))"', ui)
def said(st):
    m = re.search(r'(\d+) features? waits? for', st or ''); return int(m[1]) if m else None
for case in ['direct', 'plane']:
    for run in range(2):
        path = WORK/f'count-{case}-{run}.solid'; shutil.copy(WORK/f'w6/{case}.solid', path)
        with opened(path, f'count-{case}-{run}') as w:
            for visit in ['open', 'rebuild']:
                if visit == 'rebuild': w.rc('key', 'c=KeyB', 'ctrl=1', 'wait=1')
                ui = w.until('a settled count', lambda: (lambda u: u if '(checking)' not in u and 'checking exact' not in u and said(w.status()) is not None else None)(w.ui()))
                print('COUNT', case, run, visit, 'status says', said(w.status()), 'tree waiting', len(waiting(ui)), '|', w.status()[:160], flush=True)
